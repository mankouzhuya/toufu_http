pub mod config;
pub mod error;
pub mod handlers;
pub mod models;
pub mod services;
pub mod utils;

#[cfg(feature = "gui")]
pub mod gui;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::AppConfig;
use crate::handlers::create_router;
use crate::services::file_service::FileService;
use crate::services::auth_service::AuthService;
use crate::models::auth::{AuthConfig, User};

fn local_ip_address() -> String {
    std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            let _ = socket.connect((std::net::Ipv4Addr::new(8, 8, 8, 8), 80));
            socket.local_addr()
        })
        .map(|addr| match addr.ip() {
            std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => ip.to_string(),
            _ => "127.0.0.1".to_string(),
        })
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

/// Get all IPv4 addresses on the system (including multiple network interfaces)
fn get_all_ipv4_addresses() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        get_windows_ipv4_addresses()
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        // Fallback for non-Windows systems
        vec![local_ip_address()]
    }
}

/// Get IPv4 addresses on Windows using Windows API
#[cfg(target_os = "windows")]
fn get_windows_ipv4_addresses() -> Vec<String> {
    use windows::Win32::NetworkManagement::IpHelper::{
        GetAdaptersInfo, IP_ADAPTER_INFO,
    };
    
    let mut addresses: Vec<String> = Vec::new();
    
    // First call to get the size needed
    let mut size: u32 = 0;
    let result = unsafe { GetAdaptersInfo(None, &mut size) };
    
    if result != 0 || size == 0 {
        // Fallback to simple method
        return vec![local_ip_address()];
    }
    
    // Allocate buffer
    let buffer_size = size as usize;
    let mut buffer: Vec<u8> = vec![0u8; buffer_size];
    
    // Second call to get the actual data
    let result = unsafe {
        GetAdaptersInfo(
            Some(buffer.as_mut_ptr() as *mut IP_ADAPTER_INFO),
            &mut size,
        )
    };
    
    if result != 0 {
        return vec![local_ip_address()];
    }
    
    // Parse the adapter info linked list
    let mut current = buffer.as_ptr() as *const IP_ADAPTER_INFO;
    
    while !current.is_null() {
        unsafe {
            let adapter = &*current;
            
            // Iterate through IP addresses for this adapter
            let mut ip_ptr = adapter.IpAddressList.Next;
            
            // First address is in the struct itself
            let ip_str = std::ffi::CStr::from_ptr(adapter.IpAddressList.IpAddress.String.as_ptr() as *const i8)
                .to_string_lossy()
                .to_string();
            
            if !ip_str.starts_with("0.0.0.0") && !ip_str.is_empty() {
                addresses.push(ip_str);
            }
            
            // Additional addresses in the linked list
            while !ip_ptr.is_null() {
                let ip_addr = &*ip_ptr;
                let ip_str = std::ffi::CStr::from_ptr(ip_addr.IpAddress.String.as_ptr() as *const i8)
                    .to_string_lossy()
                    .to_string();
                
                if !ip_str.starts_with("0.0.0.0") && !ip_str.is_empty() {
                    addresses.push(ip_str);
                }
                
                ip_ptr = ip_addr.Next;
            }
            
            current = adapter.Next;
        }
    }
    
    if addresses.is_empty() {
        vec![local_ip_address()]
    } else {
        addresses
    }
}

#[derive(Parser, Debug)]
#[command(name = "tofu_http")]
#[command(about = "High-performance LAN file sharing software", long_about = None)]
pub(crate) struct Args {
    /// Server port (80-65535)
    #[arg(short, long, default_value = "80")]
    port: u16,

    /// Log level (trace, debug, info, warn, error)
    #[arg(long, default_value = "info")]
    log_level: String,

    /// Shared directory path
    #[arg(short, long)]
    shared_dir: Option<PathBuf>,

    /// Disable GUI interface (only available in GUI version)
    #[cfg(feature = "gui")]
    #[arg(long)]
    no_gui: bool,

    /// Allow anonymous access (true/false)
    #[arg(long, default_value = "true")]
    allow_anonymous: bool,

    /// User credentials (format: username:password, can be specified multiple times)
    #[arg(long, value_name = "USER:PASS")]
    user: Vec<String>,
}

impl Args {
    fn parse_users(&self) -> Vec<User> {
        self.user.iter().filter_map(|s| {
            let parts: Vec<&str> = s.split(':').collect();
            if parts.len() == 2 {
                Some(User {
                    username: parts[0].to_string(),
                    password: parts[1].to_string(),
                })
            } else {
                None
            }
        }).collect()
    }

    fn to_auth_config(&self) -> AuthConfig {
        AuthConfig {
            allow_anonymous: self.allow_anonymous,
            users: self.parse_users(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Check if GUI mode is requested
    #[cfg(feature = "gui")]
    {
        // GUI版本默认启动GUI界面，除非明确指定不使用GUI
        if !args.no_gui {
            // Hide console window on Windows
            #[cfg(target_os = "windows")]
            {
                use windows::Win32::System::Console::GetConsoleWindow;
                use windows::Win32::UI::WindowsAndMessaging::ShowWindow;
                use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
                
                // Get console window handle
                let console_window = unsafe { GetConsoleWindow() };
                if !console_window.is_invalid() {
                    // Hide the console window
                    unsafe {
                        ShowWindow(console_window, SW_HIDE);
                    }
                }
            }
            
            // Load configuration
            let mut config = AppConfig::from_args(&args);
            config.auth = args.to_auth_config();
            
            // Initialize logging for GUI mode (sends logs to GUI channel)
            // Keep the guard alive for file logging to work
            let _guard = gui::init_gui_logging(&args.log_level);
            gui::run_gui(config);
            return Ok(());
        }
    }

    // Initialize logging for server mode
    init_logging(&args.log_level)?;

    // Load configuration
    let mut config = AppConfig::from_args(&args);
    config.auth = args.to_auth_config();

    // Validate configuration for server mode
    config.validate()?;

    // Run server
    run_server(config).await?;

    Ok(())
}

pub fn init_logging(level: &str) -> Result<()> {
    let log_dir = std::env::current_dir()?.join("logs");
    std::fs::create_dir_all(&log_dir)?;

    let file_appender = tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("tofu_http")
        .filename_suffix("log")
        .max_log_files(7)
        .build(log_dir)?;

    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(level));

    tracing_subscriber::registry()
        .with(filter.clone())
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stdout))
        .with(tracing_subscriber::fmt::layer().with_writer(non_blocking))
        .try_init()?;

    Ok(())
}

async fn run_server(config: AppConfig) -> Result<()> {
    tracing::info!("Starting server with config: {:?}", config);

    let file_service = FileService::new(config.shared_dir.clone());
    let auth_service = AuthService::new(config.auth.clone());
    let app = create_router(file_service, auth_service);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    let all_ips = get_all_ipv4_addresses();

    tracing::info!("Server listening on {}", addr);
    println!("Server listening on http://{}", addr);
    println!("Shared directory: {}", config.shared_dir.display());
    
    // Print all access addresses
    println!("Access addresses:");
    for ip in &all_ips {
        println!("  http://{}:{}", ip, config.port);
    }

    axum::serve(listener, app).await?;

    Ok(())
}
