use eframe::egui;
use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Instant;
use std::collections::VecDeque;

use crate::config::AppConfig;
use crate::models::auth::{AuthConfig, User};

/// Maximum number of log entries to keep
const MAX_LOG_ENTRIES: usize = 200;

/// Tab enum for the three tabs
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    ServiceInfo,
    ServiceConfig,
    AccessMode,
}

impl Tab {
    fn name(&self) -> &'static str {
        match self {
            Tab::ServiceInfo => "服务信息",
            Tab::ServiceConfig => "http配置",
            Tab::AccessMode => "访问模式",
        }
    }
}

/// Log entry for real-time log display
#[derive(Clone, Debug)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

/// Global log channel for receiving logs
static LOG_CHANNEL: once_cell::sync::Lazy<(
    crossbeam_channel::Sender<LogEntry>,
    crossbeam_channel::Receiver<LogEntry>
)> = once_cell::sync::Lazy::new(|| {
    crossbeam_channel::unbounded()
});

/// Get the log sender for use in logging layer
pub fn get_log_sender() -> crossbeam_channel::Sender<LogEntry> {
    LOG_CHANNEL.0.clone()
}

/// Initialize GUI logging - sends logs to both file and GUI channel
/// Returns the guard that must be kept alive for file logging to work
pub fn init_gui_logging(level: &str) -> anyhow::Result<tracing_appender::non_blocking::WorkerGuard> {
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    
    let log_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("logs")))
        .unwrap_or_else(|| std::env::current_dir().unwrap().join("logs"));
    std::fs::create_dir_all(&log_dir)?;

    let file_appender = tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("tofu_http")
        .filename_suffix("log")
        .max_log_files(7)
        .build(log_dir)?;

    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(level));
    
    // Create a layer that sends logs to the GUI channel
    let gui_layer = GuiLogLayer::new(LOG_CHANNEL.0.clone());
    
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_writer(non_blocking))
        .with(gui_layer)
        .try_init()?;
    
    Ok(guard)
}

/// Custom tracing layer for GUI log display
struct GuiLogLayer {
    sender: crossbeam_channel::Sender<LogEntry>,
}

impl GuiLogLayer {
    fn new(sender: crossbeam_channel::Sender<LogEntry>) -> Self {
        Self { sender }
    }
}

impl<S> tracing_subscriber::Layer<S> for GuiLogLayer
where
    S: tracing::Subscriber,
{
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        let metadata = event.metadata();
        let level = metadata.level().to_string().to_uppercase();
        
        // Get timestamp
        let timestamp = chrono::Local::now().format("%H:%M:%S").to_string();
        
        // Get message
        let mut message = String::new();
        let mut visitor = MessageVisitor { message: &mut message };
        event.record(&mut visitor);
        
        // Send to GUI channel
        let entry = LogEntry {
            timestamp,
            level,
            message,
        };
        
        // Ignore send errors (channel might be full)
        let _ = self.sender.send(entry);
    }
}

/// Visitor to extract message from tracing event
struct MessageVisitor<'a> {
    message: &'a mut String,
}

impl tracing::field::Visit for MessageVisitor<'_> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "message" {
            *self.message = value.to_string();
        }
    }
    
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            *self.message = format!("{:?}", value);
        }
    }
}

/// Server state shared between GUI and HTTP server
pub struct ServerState {
    pub running: bool,
    pub port: u16,
    pub https_port: u16,
    pub log_level: String,
    pub shared_dir: String,
    pub error_message: Option<String>,
    pub server_handle: Option<tokio::task::JoinHandle<()>>,
    pub shutdown_signal: Option<Arc<Mutex<bool>>>,
    pub auth: AuthConfig,
    pub all_ips: Vec<String>,
    /// HTTPS certificate path
    pub cert_path: Option<String>,
    /// HTTPS private key path
    pub key_path: Option<String>,
    /// Whether HTTPS is enabled (auto-detected from cert/key paths)
    pub use_https: bool,
    /// Server start time for calculating uptime
    pub start_time: Option<Instant>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self {
            running: false,
            port: 80,
            https_port: 443,
            log_level: "info".to_string(),
            shared_dir: String::new(),
            error_message: None,
            server_handle: None,
            shutdown_signal: None,
            auth: AuthConfig::default(),
            all_ips: get_all_ipv4_addresses(),
            cert_path: None,
            key_path: None,
            use_https: false,
            start_time: None,
        }
    }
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

fn local_ip_address() -> String {
    std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            let _ = socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80));
            socket.local_addr()
        })
        .map(|addr| match addr.ip() {
            IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => ip.to_string(),
            _ => "127.0.0.1".to_string(),
        })
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

/// Format uptime duration to human readable string
fn format_uptime(duration: std::time::Duration) -> String {
    let total_secs = duration.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    
    if hours > 0 {
        format!("{}小时 {}分钟 {}秒", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}分钟 {}秒", minutes, seconds)
    } else {
        format!("{}秒", seconds)
    }
}

/// Main GUI application
pub struct ToFuApp {
    state: Arc<Mutex<ServerState>>,
    /// Current tab selection
    current_tab: Tab,
    /// Port input (shared for HTTP and HTTPS)
    port_input: String,
    log_level: String,
    shared_dir: String,
    port_error: Option<String>,
    dir_error: Option<String>,
    auth_error: Option<String>,
    /// Global startup error message (shown in bottom panel)
    startup_error: Option<String>,
    // Auth configuration UI state
    auth_mode: AuthMode, // 0 = Anonymous, 1 = Authorized
    users: Vec<(String, String)>, // (username, password)
    new_username: String,
    new_password: String,
    // HTTPS configuration UI state
    cert_path: String,
    key_path: String,
    cert_error: Option<String>,
    key_error: Option<String>,
    // Log entries for real-time display
    log_entries: VecDeque<LogEntry>,
    // Protocol mode (HTTP or HTTPS)
    protocol_mode: ProtocolMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Anonymous = 0,
    Authorized = 1,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProtocolMode {
    Http = 0,
    Https = 1,
}

impl ToFuApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, state: Arc<Mutex<ServerState>>) -> Self {
        // Get the current executable directory as default shared directory
        let default_shared_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_string_lossy().to_string()))
            .unwrap_or_else(|| ".".to_string());
        
        let (port, log_level, shared_dir, auth_mode, users, cert_path, key_path, protocol_mode) = {
            let s = state.lock().unwrap();
            (
                s.port.to_string(),
                s.log_level.clone(),
                if s.shared_dir.is_empty() { default_shared_dir.clone() } else { s.shared_dir.clone() },
                if s.auth.allow_anonymous { AuthMode::Anonymous } else { AuthMode::Authorized },
                s.auth.users.iter().map(|u| (u.username.clone(), u.password.clone())).collect(),
                s.cert_path.clone().unwrap_or_default(),
                s.key_path.clone().unwrap_or_default(),
                if s.use_https { ProtocolMode::Https } else { ProtocolMode::Http },
            )
        };
        
        Self {
            state,
            current_tab: Tab::ServiceInfo,
            port_input: port,
            log_level,
            shared_dir,
            port_error: None,
            dir_error: None,
            auth_error: None,
            startup_error: None,
            auth_mode,
            users,
            new_username: String::new(),
            new_password: String::new(),
            cert_path,
            key_path,
            cert_error: None,
            key_error: None,
            log_entries: VecDeque::with_capacity(MAX_LOG_ENTRIES),
            protocol_mode,
        }
    }

    fn validate_port(&mut self) -> bool {
        let port: Result<u16, _> = self.port_input.parse();
        match port {
            Ok(p) if p >= 80 => {
                self.port_error = None;
                self.state.lock().unwrap().port = p;
                true
            }
            Ok(_) => {
                self.port_error = Some("端口必须在80-65535范围内".to_string());
                false
            }
            Err(_) => {
                self.port_error = Some("请输入有效的端口号".to_string());
                false
            }
        }
    }

    fn validate_dir(&mut self) -> bool {
        if self.shared_dir.trim().is_empty() {
            self.dir_error = Some("请选择共享目录".to_string());
            return false;
        }
        let path = PathBuf::from(&self.shared_dir);
        if !path.exists() || !path.is_dir() {
            self.dir_error = Some("目录不存在或不是有效目录".to_string());
            return false;
        }
        self.dir_error = None;
        self.state.lock().unwrap().shared_dir = self.shared_dir.clone();
        true
    }

    fn validate_auth(&mut self) -> bool {
        if self.auth_mode == AuthMode::Anonymous {
            self.auth_error = None;
            return true;
        }
        
        // If using authorized mode, must have at least one user
        if self.users.is_empty() {
            self.auth_error = Some("授权访问模式下，必须至少配置一个用户".to_string());
            return false;
        }
        
        // Check for empty usernames or passwords
        for (username, password) in &self.users {
            if username.trim().is_empty() {
                self.auth_error = Some("用户名不能为空".to_string());
                return false;
            }
            if password.trim().is_empty() {
                self.auth_error = Some("密码不能为空".to_string());
                return false;
            }
        }
        
        // Check for duplicate usernames
        let mut seen = std::collections::HashSet::new();
        for (username, _) in &self.users {
            if seen.contains(username) {
                self.auth_error = Some("用户名不能重复".to_string());
                return false;
            }
            seen.insert(username.clone());
        }
        
        self.auth_error = None;
        true
    }
    
    fn validate_https(&mut self) -> bool {
        if self.protocol_mode == ProtocolMode::Http {
            self.cert_error = None;
            self.key_error = None;
            let mut s = self.state.lock().unwrap();
            s.cert_path = None;
            s.key_path = None;
            s.use_https = false;
            return true;
        }
        
        // If HTTPS is enabled, validate cert and key
        let cert_provided = !self.cert_path.trim().is_empty();
        let key_provided = !self.key_path.trim().is_empty();
        
        if cert_provided && key_provided {
            // Validate certificate file
            let cert_path = PathBuf::from(self.cert_path.trim());
            if !cert_path.exists() || !cert_path.is_file() {
                self.cert_error = Some("证书文件不存在或不是有效文件".to_string());
                return false;
            }
            self.cert_error = None;
            
            // Validate key file
            let key_path = PathBuf::from(self.key_path.trim());
            if !key_path.exists() || !key_path.is_file() {
                self.key_error = Some("密钥文件不存在或不是有效文件".to_string());
                return false;
            }
            self.key_error = None;
            
            // Update state with HTTPS config
            let mut s = self.state.lock().unwrap();
            s.cert_path = Some(self.cert_path.trim().to_string());
            s.key_path = Some(self.key_path.trim().to_string());
            s.use_https = true;
            
            true
        } else {
            if !cert_provided {
                self.cert_error = Some("请选择证书文件".to_string());
            }
            if !key_provided {
                self.key_error = Some("请选择密钥文件".to_string());
            }
            false
        }
    }

    fn add_user(&mut self) {
        if self.users.len() >= 3 {
            self.auth_error = Some("最多只能添加3个用户".to_string());
            return;
        }
        
        if self.new_username.trim().is_empty() {
            self.auth_error = Some("用户名不能为空".to_string());
            return;
        }
        
        if self.new_password.trim().is_empty() {
            self.auth_error = Some("密码不能为空".to_string());
            return;
        }
        
        // Check for duplicate
        if self.users.iter().any(|(u, _)| u == self.new_username.trim()) {
            self.auth_error = Some("用户名已存在".to_string());
            return;
        }
        
        self.users.push((self.new_username.trim().to_string(), self.new_password.trim().to_string()));
        self.new_username.clear();
        self.new_password.clear();
        self.auth_error = None;
    }

    fn remove_user(&mut self, index: usize) {
        if index < self.users.len() {
            self.users.remove(index);
        }
    }

    fn start_server(&mut self) {
        // Clear previous startup error
        self.startup_error = None;
        
        // Run all validations and collect errors
        let port_valid = self.validate_port();
        let dir_valid = self.validate_dir();
        let auth_valid = self.validate_auth();
        let https_valid = self.validate_https();
        
        if !port_valid || !dir_valid || !auth_valid || !https_valid {
            // Collect all error messages
            let errors: Vec<String> = [
                &self.port_error,
                &self.dir_error,
                &self.auth_error,
                &self.cert_error,
                &self.key_error,
            ]
            .iter()
            .filter_map(|e| e.as_ref().cloned())
            .collect();
            
            if !errors.is_empty() {
                self.startup_error = Some(errors.join("；"));
            }
            return;
        }

        // Update auth config in state
        {
            let mut s = self.state.lock().unwrap();
            s.auth = AuthConfig {
                allow_anonymous: self.auth_mode == AuthMode::Anonymous,
                users: self.users.iter().map(|(u, p)| User {
                    username: u.clone(),
                    password: p.clone(),
                }).collect(),
            };
            s.all_ips = get_all_ipv4_addresses();
            s.start_time = Some(Instant::now());
        }

        let state = self.state.clone();
        let port = state.lock().unwrap().port;
        let shared_dir = PathBuf::from(&state.lock().unwrap().shared_dir);
        let log_level = state.lock().unwrap().log_level.clone();
        let auth_config = state.lock().unwrap().auth.clone();
        let use_https = state.lock().unwrap().use_https;
        let cert_path = state.lock().unwrap().cert_path.clone();
        let key_path = state.lock().unwrap().key_path.clone();
        
        // Create shutdown signal
        let shutdown = Arc::new(Mutex::new(false));
        state.lock().unwrap().shutdown_signal = Some(shutdown.clone());
        
        // Clone state for the async task
        let state_for_task = state.clone();
        
        // Start server in background
        let handle = tokio::spawn(async move {
            if let Err(e) = run_http_server(
                port, 
                shared_dir, 
                log_level, 
                auth_config, 
                shutdown, 
                state_for_task.clone(),
                use_https,
                cert_path,
                key_path
            ).await {
                let mut s = state_for_task.lock().unwrap();
                s.error_message = Some(format!("服务器启动失败: {}", e));
                s.running = false;
            }
        });
        
        state.lock().unwrap().server_handle = Some(handle);
        state.lock().unwrap().running = true;
        state.lock().unwrap().error_message = None;
    }

    fn stop_server(&mut self) {
        let state = self.state.clone();
        let mut s = state.lock().unwrap();
        
        // Signal shutdown
        if let Some(shutdown) = &s.shutdown_signal {
            *shutdown.lock().unwrap() = true;
        }
        
        // Wait for server to stop (with timeout)
        if let Some(handle) = s.server_handle.take() {
            tokio::spawn(async move {
                tokio::time::timeout(tokio::time::Duration::from_secs(5), handle).await.ok();
            });
        }
        
        s.running = false;
        s.shutdown_signal = None;
        s.start_time = None;
    }
    
    /// Collect new log entries from the channel
    fn collect_logs(&mut self) {
        while let Ok(entry) = LOG_CHANNEL.1.try_recv() {
            if self.log_entries.len() >= MAX_LOG_ENTRIES {
                self.log_entries.pop_front();
            }
            self.log_entries.push_back(entry);
        }
    }
    
    /// Render the Service Info tab
    fn render_service_info_tab(&mut self, ui: &mut egui::Ui, is_running: bool) {
        // 固定宽度常量 - 与http配置tab保持一致
        const FIXED_WIDTH: f32 = 450.0;
        
        // Status panel - 固定尺寸
        let (current_port, error_msg, all_ips, use_https, start_time) = {
            let s = self.state.lock().unwrap();
            (s.port, s.error_message.clone(), s.all_ips.clone(), s.use_https, s.start_time)
        };
        
        // 运行状态组件 - 固定宽度和高度
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(FIXED_WIDTH);
            ui.set_max_width(FIXED_WIDTH);
            ui.label(egui::RichText::new("运行状态").strong().size(14.0));
            ui.add_space(8.0);
            
            ui.horizontal(|ui| {
                let (text, color) = if is_running {
                    ("● 运行中", egui::Color32::GREEN)
                } else {
                    ("● 未运行", egui::Color32::GRAY)
                };
                ui.colored_label(color, egui::RichText::new(text).size(14.0));
            });
            
            // Uptime display
            if is_running {
                if let Some(start) = start_time {
                    let uptime = start.elapsed();
                    ui.horizontal(|ui| {
                        ui.label("运行时长:");
                        ui.label(egui::RichText::new(format_uptime(uptime)).color(egui::Color32::from_rgb(64, 158, 255)));
                    });
                }
            }
            
            if let Some(err) = error_msg {
                ui.add_space(5.0);
                ui.colored_label(egui::Color32::RED, err);
            }
        });
        
        ui.add_space(15.0);
        
        // Access addresses
        if is_running {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(FIXED_WIDTH);
                ui.set_max_width(FIXED_WIDTH);
                ui.label(egui::RichText::new("访问地址").strong().size(14.0));
                ui.add_space(8.0);
                
                let protocol = if use_https { "https" } else { "http" };
                let port = current_port;
                
                for ip in &all_ips {
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.colored_label(egui::Color32::from_rgb(64, 158, 255), 
                            format!("{}://{}:{}", protocol, ip, port));
                    });
                }
            });
            
            ui.add_space(15.0);
        }
        
        // 服务日志组件 - 固定宽度和高度
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(FIXED_WIDTH);
            ui.set_max_width(FIXED_WIDTH);
            ui.label(egui::RichText::new("服务日志").strong().size(14.0));
            ui.add_space(8.0);
            
            // 获取可用宽度
            let available_width = ui.available_width();
            
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    egui::Frame::NONE
                        .fill(egui::Color32::from_rgb(30, 30, 30))
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.set_min_width(available_width - 16.0); // 减去内边距
                            if self.log_entries.is_empty() {
                                ui.label(egui::RichText::new("暂无日志").color(egui::Color32::GRAY));
                            } else {
                                for entry in &self.log_entries {
                                    let level_color = match entry.level.as_str() {
                                        "ERROR" => egui::Color32::RED,
                                        "WARN" => egui::Color32::YELLOW,
                                        "INFO" => egui::Color32::GREEN,
                                        "DEBUG" => egui::Color32::LIGHT_BLUE,
                                        "TRACE" => egui::Color32::GRAY,
                                        _ => egui::Color32::WHITE,
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(&entry.timestamp).color(egui::Color32::GRAY).size(11.0));
                                        ui.label(egui::RichText::new(&entry.level).color(level_color).size(11.0));
                                        // 使用 wrap 方式显示消息，防止溢出
                                        ui.add(
                                            egui::Label::new(egui::RichText::new(&entry.message).color(egui::Color32::WHITE).size(11.0))
                                                .wrap()
                                        );
                                    });
                                }
                            }
                        });
                });
        });
    }
    
    /// Render the Service Config tab
    fn render_service_config_tab(&mut self, ui: &mut egui::Ui, is_locked: bool) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // 固定宽度常量
            const FIXED_WIDTH: f32 = 450.0;
            
            // 日志级别配置 - 固定宽度
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(FIXED_WIDTH);
                ui.set_min_height(60.0);
                ui.label(egui::RichText::new("日志级别配置").strong().size(14.0));
                ui.add_space(8.0);
                
                ui.add_enabled_ui(!is_locked, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("日志级别:");
                        egui::ComboBox::from_label("")
                            .selected_text(&self.log_level)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.log_level, "trace".to_string(), "trace");
                                ui.selectable_value(&mut self.log_level, "debug".to_string(), "debug");
                                ui.selectable_value(&mut self.log_level, "info".to_string(), "info");
                                ui.selectable_value(&mut self.log_level, "warn".to_string(), "warn");
                                ui.selectable_value(&mut self.log_level, "error".to_string(), "error");
                            });
                    });
                    self.state.lock().unwrap().log_level = self.log_level.clone();
                });
            });
            
            ui.add_space(15.0);
            
            // 共享目录配置 - 固定宽度
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(FIXED_WIDTH);
                ui.set_min_height(60.0);
                ui.label(egui::RichText::new("共享目录配置").strong().size(14.0));
                ui.add_space(8.0);
                
                ui.add_enabled_ui(!is_locked, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("目录路径:");
                        ui.add(egui::TextEdit::singleline(&mut self.shared_dir).desired_width(280.0));
                        if ui.button("浏览...").clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                self.shared_dir = path.to_string_lossy().to_string();
                            }
                        }
                    });
                    if let Some(err) = &self.dir_error {
                        ui.colored_label(egui::Color32::RED, err);
                    }
                });
            });
            
            ui.add_space(15.0);
            
            // 协议配置 - 固定宽度
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(FIXED_WIDTH);
                ui.label(egui::RichText::new("协议配置").strong().size(14.0));
                ui.add_space(8.0);
                
                ui.add_enabled_ui(!is_locked, |ui| {
                    // 协议模式选择 - 同一行水平排列
                    ui.horizontal(|ui| {
                        let old_mode = self.protocol_mode;
                        if ui.radio_value(&mut self.protocol_mode, ProtocolMode::Http, "启用HTTP").clicked() {
                            if old_mode == ProtocolMode::Https && self.port_input == "443" {
                                self.port_input = "80".to_string();
                            }
                            self.cert_error = None;
                            self.key_error = None;
                        }
                        
                        ui.add_space(20.0);
                        
                        if ui.radio_value(&mut self.protocol_mode, ProtocolMode::Https, "启用HTTPS").clicked() {
                            if old_mode == ProtocolMode::Http && self.port_input == "80" {
                                self.port_input = "443".to_string();
                            }
                        }
                    });
                    
                    ui.add_space(10.0);
                    
                    // 端口输入框 - 移除灰色说明文字
                    let port_label = if self.protocol_mode == ProtocolMode::Http { "HTTP端口:" } else { "HTTPS端口:" };
                    ui.horizontal(|ui| {
                        ui.label(port_label);
                        ui.add(egui::TextEdit::singleline(&mut self.port_input).desired_width(80.0));
                    });
                    
                    // HTTPS cert/key (only show when HTTPS mode)
                    if self.protocol_mode == ProtocolMode::Https {
                        ui.add_space(8.0);
                        
                        // Certificate path
                        ui.horizontal(|ui| {
                            ui.label("证书文件:");
                            ui.add(egui::TextEdit::singleline(&mut self.cert_path).desired_width(220.0));
                            if ui.button("选择...").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("证书文件", &["pem", "crt", "cer"])
                                    .pick_file() {
                                    self.cert_path = path.to_string_lossy().to_string();
                                }
                            }
                        });
                        if let Some(err) = &self.cert_error {
                            ui.colored_label(egui::Color32::RED, err);
                        }
                        
                        ui.add_space(5.0);
                        
                        // Key path
                        ui.horizontal(|ui| {
                            ui.label("密钥文件:");
                            ui.add(egui::TextEdit::singleline(&mut self.key_path).desired_width(220.0));
                            if ui.button("选择...").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("密钥文件", &["pem", "key"])
                                    .pick_file() {
                                    self.key_path = path.to_string_lossy().to_string();
                                }
                            }
                        });
                        if let Some(err) = &self.key_error {
                            ui.colored_label(egui::Color32::RED, err);
                        }
                    }
                    
                    if let Some(err) = &self.port_error {
                        ui.colored_label(egui::Color32::RED, err);
                    }
                });
            });
            
            if is_locked {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("⚠ 服务运行时配置项已锁定").color(egui::Color32::from_rgb(255, 140, 0)));
            }
        });
    }
    
    /// Render the Access Mode tab
    fn render_access_mode_tab(&mut self, ui: &mut egui::Ui, is_locked: bool) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // 固定宽度常量
            const FIXED_WIDTH: f32 = 450.0;
            
            // 访问模式配置 - 固定宽度（设置最小和最大宽度）
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(FIXED_WIDTH);
                ui.set_max_width(FIXED_WIDTH);
                ui.label(egui::RichText::new("访问模式配置").strong().size(14.0));
                ui.add_space(10.0);
                
                ui.add_enabled_ui(!is_locked, |ui| {
                    // Auth mode selection using radio buttons
                    ui.horizontal(|ui| {
                        if ui.radio_value(&mut self.auth_mode, AuthMode::Anonymous, "匿名访问").clicked() {
                            self.auth_error = None;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        ui.label(egui::RichText::new("允许任何人访问，无需登录").color(egui::Color32::GRAY));
                    });
                    
                    ui.add_space(10.0);
                    
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.auth_mode, AuthMode::Authorized, "授权访问");
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        ui.label(egui::RichText::new("需要登录验证才能访问").color(egui::Color32::GRAY));
                    });
                    
                    ui.add_space(10.0);
                    
                    // User configuration (only when authorized mode is selected)
                    if self.auth_mode == AuthMode::Authorized {
                        ui.separator();
                        ui.add_space(10.0);
                        
                        ui.label(egui::RichText::new("用户配置 (最多3个用户)").strong());
                        ui.add_space(8.0);
                        
                        // Display existing users - collect indices to remove first
                        let mut to_remove: Option<usize> = None;
                        for (i, (username, _password)) in self.users.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("用户{}: {}", i + 1, username));
                                // 删除按钮 - 右对齐，垂直居中
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let delete_btn = egui::Button::new(
                                        egui::RichText::new("X").size(12.0)
                                    )
                                    .fill(egui::Color32::from_rgb(220, 68, 68))
                                    .corner_radius(4.0)
                                    .min_size(egui::vec2(24.0, 24.0));
                                    
                                    if ui.add(delete_btn).clicked() {
                                        to_remove = Some(i);
                                    }
                                });
                            });
                        }
                        
                        // Remove user after iteration
                        if let Some(index) = to_remove {
                            self.remove_user(index);
                        }
                        
                        // Add new user - 居中布局
                        if self.users.len() < 3 {
                            // 分割线 - 与用户列表区分
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(3.0);
                            
                            // 添加新用户标题 - 居中显示
                            ui.horizontal(|ui| {
                                ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                                    ui.label(egui::RichText::new("添加新用户").strong().size(14.0));
                                });
                            });
                            ui.add_space(3.0);
                            
                            // 用户名输入 - 居中显示，文字垂直居中
                            ui.horizontal(|ui| {
                                ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.add_sized([280.0, 28.0], egui::TextEdit::singleline(&mut self.new_username)
                                            .hint_text("用户名"));
                                    });
                                });
                            });
                            
                            ui.add_space(6.0);
                            
                            // 密码输入 - 居中显示，文字垂直居中
                            ui.horizontal(|ui| {
                                ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.add_sized([280.0, 28.0], egui::TextEdit::singleline(&mut self.new_password)
                                            .hint_text("密码")
                                            .password(true));
                                    });
                                });
                            });
                            
                            ui.add_space(10.0);
                            
                            // 添加用户按钮 - 居中显示，不占满整行
                            ui.horizontal(|ui| {
                                // 计算居中需要的左侧空间
                                let available_width = ui.available_width();
                                let button_width = 120.0;
                                let left_space = (available_width - button_width) / 2.0;
                                if left_space > 0.0 {
                                    ui.add_space(left_space);
                                }
                                
                                let add_btn = egui::Button::new(
                                    egui::RichText::new("添加用户")
                                        .strong()
                                        .color(egui::Color32::WHITE)
                                        .size(14.0)
                                )
                                .fill(egui::Color32::from_rgb(64, 158, 255))
                                .corner_radius(6.0)
                                .min_size(egui::vec2(120.0, 36.0));
                                
                                if ui.add(add_btn).clicked() {
                                    self.add_user();
                                }
                            });
                        }
                    }
                });
                
                // 锁定提示 - 放在固定宽度容器内
                if is_locked {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("服务运行时配置项已锁定").color(egui::Color32::from_rgb(255, 140, 0)));
                }
            });
        });
    }
}

impl eframe::App for ToFuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Refresh UI periodically
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        
        // Collect logs from channel
        self.collect_logs();
        
        // Get running state
        let is_running = self.state.lock().unwrap().running;
        let is_locked = is_running;
        
        // 固定底部面板 - 使用 Panel::bottom (new API)
        let panel_height = if self.startup_error.is_some() { 130.0 } else { 100.0 };
        egui::Panel::bottom("bottom_panel")
            .default_size(panel_height)
            .show_inside(ui, |ui| {
                ui.add_space(10.0);
                
                // Help text
                ui.vertical_centered(|ui| {
                    if is_running {
                        ui.small("其他设备可通过上述地址访问本机共享文件");
                    } else {
                        ui.small("配置完成后，点击启动服务");
                    }
                });
                
                // Show startup error message
                if let Some(err) = &self.startup_error {
                    ui.add_space(5.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(err).color(egui::Color32::RED).size(12.0));
                    });
                }
                
                ui.add_space(8.0);
                
                // Control buttons - 居中固定
                ui.vertical_centered(|ui| {
                    if is_running {
                        // Stop button - red background, white text
                        let stop_button = egui::Button::new(
                            egui::RichText::new("⏹ 停止服务")
                                .strong()
                                .size(16.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(220, 68, 68))
                        .min_size(egui::vec2(200.0, 40.0))
                        .corner_radius(8.0);
                        
                        if ui.add(stop_button).clicked() {
                            self.stop_server();
                            self.startup_error = None; // Clear error when stopping
                        }
                    } else {
                        // Start button - green background, white text
                        let start_button = egui::Button::new(
                            egui::RichText::new("▶ 启动服务")
                                .strong()
                                .size(16.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(46, 125, 50))
                        .min_size(egui::vec2(200.0, 40.0))
                        .corner_radius(8.0);
                        
                        if ui.add(start_button).clicked() {
                            self.start_server();
                        }
                    }
                });
            });
        
        // Main content panel
        egui::CentralPanel::default().show_inside(ui, |ui| {
            // Title
            ui.vertical_centered(|ui| {
                ui.heading("ToFu Http");
                ui.label("局域网文件共享服务器");
            });
            
            ui.add_space(10.0);
            
            // Tab bar
            ui.horizontal(|ui| {
                for tab in [Tab::ServiceInfo, Tab::ServiceConfig, Tab::AccessMode] {
                    let is_selected = self.current_tab == tab;
                    let text = egui::RichText::new(tab.name()).size(13.0);
                    
                    let button = if is_selected {
                        egui::Button::new(text.strong())
                            .fill(egui::Color32::from_rgb(64, 158, 255))
                    } else {
                        egui::Button::new(text)
                    };
                    
                    if ui.add(button).clicked() {
                        self.current_tab = tab;
                    }
                }
            });
            
            ui.separator();
            
            // Tab content area with scroll
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.current_tab {
                    Tab::ServiceInfo => self.render_service_info_tab(ui, is_running),
                    Tab::ServiceConfig => self.render_service_config_tab(ui, is_locked),
                    Tab::AccessMode => self.render_access_mode_tab(ui, is_locked),
                }
            });
        });
    }
}

/// Run HTTP server with shutdown signal
async fn run_http_server(
    port: u16,
    shared_dir: PathBuf,
    _log_level: String,
    auth_config: AuthConfig,
    shutdown: Arc<Mutex<bool>>,
    state: Arc<Mutex<ServerState>>,
    use_https: bool,
    cert_path: Option<String>,
    key_path: Option<String>,
) -> anyhow::Result<()> {
    use crate::handlers::create_router;
    use crate::services::file_service::FileService;
    use crate::services::auth_service::AuthService;
    use axum_server::tls_rustls::RustlsConfig;
    
    // Logging is already initialized in main.rs
    
    // Create file service
    let file_service = FileService::new(shared_dir.clone());
    
    // Create auth service
    let auth_service = AuthService::new(auth_config);
    
    // Create router
    let app = create_router(file_service, auth_service);
    
    // Bind address
    let addr = format!("0.0.0.0:{}", port);
    
    if use_https {
        // HTTPS mode
        let cert = cert_path.unwrap_or_default();
        let key = key_path.unwrap_or_default();
        
        tracing::info!("Starting HTTPS server on {} with cert: {}, key: {}", addr, cert, key);
        
        // Configure TLS using axum-server
        let config = RustlsConfig::from_pem_file(&cert, &key)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to create TLS config: {}", e))?;
        
        // Update state with success
        {
            let mut s = state.lock().unwrap();
            s.error_message = None;
            s.all_ips = get_all_ipv4_addresses();
        }
        
        // Run HTTPS server
        axum_server::bind_rustls(addr.parse()?, config)
            .serve(app.into_make_service())
            .await?;
        
        tracing::info!("HTTPS server stopped on port {}", port);
    } else {
        // HTTP mode
        tracing::info!("Starting HTTP server on {}", addr);
        
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        
        // Update state with success
        {
            let mut s = state.lock().unwrap();
            s.error_message = None;
            s.all_ips = get_all_ipv4_addresses();
        }
        
        // Run HTTP server with shutdown check
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                while !*shutdown.lock().unwrap() {
                    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                }
            })
            .await?;
        
        tracing::info!("HTTP server stopped on port {}", port);
    }
    
    Ok(())
}

/// Run the GUI application
pub fn run_gui(config: AppConfig) {
    // Get the current executable directory as default
    let default_shared_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_string_lossy().to_string()))
        .unwrap_or_else(|| ".".to_string());
    
    let state = Arc::new(Mutex::new(ServerState {
        running: false,
        port: config.port,
        https_port: 443,
        log_level: config.log_level.clone(),
        shared_dir: if config.shared_dir.to_string_lossy().is_empty() { 
            default_shared_dir 
        } else { 
            config.shared_dir.to_string_lossy().to_string() 
        },
        error_message: None,
        server_handle: None,
        shutdown_signal: None,
        auth: config.auth.clone(),
        all_ips: get_all_ipv4_addresses(),
        cert_path: None,
        key_path: None,
        use_https: false,
        start_time: None,
    }));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 550.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_fullscreen(false)
            .with_title("ToFu Http"),
        ..Default::default()
    };

    eframe::run_native(
        "ToFu Http",
        options,
        Box::new(|cc| {
            // 设置中文字体
            setup_chinese_fonts(&cc.egui_ctx);
            Ok(Box::new(ToFuApp::new(cc, state)))
        }),
    ).expect("Failed to run GUI");
}

/// Setup Chinese font support
fn setup_chinese_fonts(ctx: &egui::Context) {
    use std::sync::Arc;
    
    let mut fonts = egui::FontDefinitions::default();
    
    // 在Windows上使用系统字体
    #[cfg(target_os = "windows")]
    {
        // 尝试加载微软雅黑字体
        if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\msyh.ttc") {
            fonts.font_data.insert(
                "msyh".to_owned(),
                Arc::new(egui::FontData::from_owned(font_data)),
            );
            
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "msyh".to_owned());
            
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "msyh".to_owned());
        } else if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\simhei.ttf") {
            // 尝试黑体
            fonts.font_data.insert(
                "simhei".to_owned(),
                Arc::new(egui::FontData::from_owned(font_data)),
            );
            
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "simhei".to_owned());
            
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "simhei".to_owned());
        } else if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\simsun.ttc") {
            // 尝试宋体
            fonts.font_data.insert(
                "simsun".to_owned(),
                Arc::new(egui::FontData::from_owned(font_data)),
            );
            
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "simsun".to_owned());
            
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "simsun".to_owned());
        }
    }
    
    ctx.set_fonts(fonts);
}