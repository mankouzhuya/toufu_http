use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use crate::models::auth::{AuthConfig, LoginRequest, LoginResponse, CaptchaResponse};

/// Login attempt tracking
#[derive(Clone)]
struct LoginAttempt {
    count: u32,
    first_attempt: Instant,
}

/// Captcha data
#[derive(Clone)]
struct CaptchaData {
    code: String,
    created: Instant,
}

/// Authentication service
#[derive(Clone)]
pub struct AuthService {
    config: Arc<Mutex<AuthConfig>>,
    login_attempts: Arc<Mutex<HashMap<String, LoginAttempt>>>,
    captcha_store: Arc<Mutex<HashMap<String, CaptchaData>>>,
    sessions: Arc<Mutex<HashMap<String, Instant>>>,
}

impl AuthService {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            config: Arc::new(Mutex::new(config)),
            login_attempts: Arc::new(Mutex::new(HashMap::new())),
            captcha_store: Arc::new(Mutex::new(HashMap::new())),
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Update auth configuration
    pub async fn update_config(&self, config: AuthConfig) {
        *self.config.lock().await = config;
    }

    /// Get current auth configuration
    pub async fn get_config(&self) -> AuthConfig {
        self.config.lock().await.clone()
    }

    /// Check if anonymous access is allowed
    pub async fn allow_anonymous(&self) -> bool {
        self.config.lock().await.allow_anonymous
    }

    /// Generate captcha image (simple PNG with text)
    pub async fn generate_captcha(&self) -> CaptchaResponse {
        use rand::Rng;
        use rand::rngs::OsRng;
        
        // Generate random 4-character code
        let mut rng = OsRng;
        let chars = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let code: String = (0..4)
            .map(|_| {
                let idx = rng.gen_range(0..chars.len());
                chars.chars().nth(idx).unwrap()
            })
            .collect();
        
        // Generate captcha ID
        let captcha_id = uuid::Uuid::new_v4().to_string();
        
        // Store captcha
        self.captcha_store.lock().await.insert(
            captcha_id.clone(),
            CaptchaData {
                code: code.clone(),
                created: Instant::now(),
            },
        );
        
        // Generate simple PNG image
        let image_data = generate_captcha_image(&code);
        let base64_image = base64_encode(&image_data);
        
        CaptchaResponse {
            captcha_id,
            captcha_image: format!("data:image/png;base64,{}", base64_image),
        }
    }

    /// Verify captcha
    pub async fn verify_captcha(&self, captcha_id: &str, input: &str) -> bool {
        let mut store = self.captcha_store.lock().await;
        
        if let Some(data) = store.remove(captcha_id) {
            // Check if captcha is expired (5 minutes)
            if data.created.elapsed() > Duration::from_secs(300) {
                return false;
            }
            
            return data.code.to_lowercase() == input.to_lowercase();
        }
        
        false
    }

    /// Check if captcha is required for a client
    pub async fn is_captcha_required(&self, client_id: &str) -> bool {
        let attempts = self.login_attempts.lock().await;
        
        if let Some(attempt) = attempts.get(client_id) {
            // Reset counter after 5 minutes
            if attempt.first_attempt.elapsed() > Duration::from_secs(300) {
                return false;
            }
            return attempt.count >= 3;
        }
        
        false
    }

    /// Process login request
    pub async fn login(&self, client_id: &str, request: LoginRequest) -> LoginResponse {
        let config = self.config.lock().await;
        
        // If anonymous access is allowed, login should not be called
        // But if it is called, return error indicating anonymous mode
        if config.allow_anonymous {
            return LoginResponse {
                success: false,
                token: None,
                message: "匿名访问已启用，无需登录".to_string(),
                require_captcha: false,
                username: None,
            };
        }
        
        // Check if captcha is required
        let captcha_required = self.is_captcha_required(client_id).await;
        
        if captcha_required {
            // Must provide captcha_id and captcha code
            if request.captcha_id.is_none() || request.captcha.is_none() {
                return LoginResponse {
                    success: false,
                    token: None,
                    message: "请输入验证码".to_string(),
                    require_captcha: true,
                    username: None,
                };
            }
            
            // Verify captcha
            let captcha_id = request.captcha_id.as_ref().unwrap();
            let captcha_code = request.captcha.as_ref().unwrap();
            
            if !self.verify_captcha(captcha_id, captcha_code).await {
                self.record_failed_attempt(client_id).await;
                return LoginResponse {
                    success: false,
                    token: None,
                    message: "验证码错误".to_string(),
                    require_captcha: true,
                    username: None,
                };
            }
        }
        
        // Verify credentials
        let user_found = config.users.iter().find(|u| {
            u.username == request.username && u.password == request.password
        });
        
        if let Some(user) = user_found {
            // Generate session token
            let token = generate_token();
            
            // Store session
            self.sessions.lock().await.insert(token.clone(), Instant::now());
            
            // Clear failed attempts
            self.login_attempts.lock().await.remove(client_id);
            
            LoginResponse {
                success: true,
                token: Some(token),
                message: "登录成功".to_string(),
                require_captcha: false,
                username: Some(user.username.clone()),
            }
        } else {
            self.record_failed_attempt(client_id).await;
            
            let new_captcha_required = self.is_captcha_required(client_id).await;
            
            LoginResponse {
                success: false,
                token: None,
                message: "用户名或密码错误".to_string(),
                require_captcha: new_captcha_required,
                username: None,
            }
        }
    }

    /// Record a failed login attempt
    async fn record_failed_attempt(&self, client_id: &str) {
        let mut attempts = self.login_attempts.lock().await;
        
        let attempt = attempts.entry(client_id.to_string()).or_insert(LoginAttempt {
            count: 0,
            first_attempt: Instant::now(),
        });
        
        // Reset timer if more than 5 minutes have passed
        if attempt.first_attempt.elapsed() > Duration::from_secs(300) {
            attempt.count = 0;
            attempt.first_attempt = Instant::now();
        }
        
        attempt.count += 1;
    }

    /// Verify a session token
    pub async fn verify_token(&self, token: &str) -> bool {
        // Anonymous token - check if anonymous access is allowed
        if token == "anonymous" {
            return self.config.lock().await.allow_anonymous;
        }
        
        let sessions = self.sessions.lock().await;
        
        if let Some(created) = sessions.get(token) {
            // Session expires after 24 hours
            if created.elapsed() > Duration::from_secs(86400) {
                return false;
            }
            return true;
        }
        
        false
    }

    /// Logout (remove session)
    pub async fn logout(&self, token: &str) {
        if token != "anonymous" {
            self.sessions.lock().await.remove(token);
        }
    }

    /// Clean up expired captchas and sessions
    pub async fn cleanup(&self) {
        let now = Instant::now();
        
        // Clean expired captchas (5 minutes)
        self.captcha_store.lock().await.retain(|_, data| {
            now.duration_since(data.created) < Duration::from_secs(300)
        });
        
        // Clean expired sessions (24 hours)
        self.sessions.lock().await.retain(|_, created| {
            now.duration_since(*created) < Duration::from_secs(86400)
        });
        
        // Clean expired login attempts (5 minutes)
        self.login_attempts.lock().await.retain(|_, attempt| {
            now.duration_since(attempt.first_attempt) < Duration::from_secs(300)
        });
    }
}

/// Generate a random token
fn generate_token() -> String {
    use rand::Rng;
    use rand::rngs::OsRng;
    let mut rng = OsRng;
    let chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    (0..32)
        .map(|_| {
            let idx = rng.gen_range(0..chars.len());
            chars.chars().nth(idx).unwrap()
        })
        .collect()
}

/// Generate a simple captcha PNG image
fn generate_captcha_image(code: &str) -> Vec<u8> {
    // Image size matching input box height (32px): 100x32 PNG image
    let width = 100;
    let height = 32;
    
    // Create raw image data (RGB)
    let mut pixels: Vec<u8> = Vec::with_capacity(width * height * 3);
    
    // Background color (light gray)
    for _ in 0..width * height {
        pixels.push(240); // R
        pixels.push(240); // G
        pixels.push(240); // B
    }
    
    // Draw text characters - larger spacing and position
    let char_width = 22;  // Spacing for 4 chars in 100px width
    let start_x = 8;
    let start_y = 4;
    
    for (i, ch) in code.chars().enumerate() {
        let x_offset = start_x + i * char_width;
        draw_char(&mut pixels, width, height, ch, x_offset, start_y);
    }
    
    // Add some noise dots
    use rand::Rng;
    use rand::rngs::OsRng;
    let mut rng = OsRng;
    for _ in 0..40 {  // Fewer noise dots for smaller image
        let x = rng.gen_range(0..width);
        let y = rng.gen_range(0..height);
        let idx = (y * width + x) * 3;
        if idx < pixels.len() - 2 {
            let gray = rng.gen_range(100..200);
            pixels[idx] = gray;
            pixels[idx + 1] = gray;
            pixels[idx + 2] = gray;
        }
    }
    
    // Create PNG file
    create_png(width, height, &pixels)
}

/// Draw a single character on the image (scaled up 3x for better visibility)
fn draw_char(pixels: &mut Vec<u8>, width: usize, _height: usize, ch: char, x_offset: usize, y_offset: usize) {
    // Simple 5x7 pixel font, scaled to 15x21 for much better visibility
    let font_data = get_font_data(ch);
    
    // Scale factor: 3x (much larger characters)
    let scale = 3;
    
    for (row, row_data) in font_data.iter().enumerate() {
        for (col, bit) in row_data.iter().enumerate() {
            if *bit {
                // Draw scaled pixels (3x3 block for each font pixel)
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = x_offset + col * scale + dx;
                        let y = y_offset + row * scale + dy;
                        if x < width {
                            let idx = (y * width + x) * 3;
                            if idx < pixels.len() - 2 {
                                // Dark color for text (black-ish)
                                pixels[idx] = 30;
                                pixels[idx + 1] = 30;
                                pixels[idx + 2] = 30;
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Get font bitmap data for a character (5x7 pixels)
fn get_font_data(ch: char) -> Vec<Vec<bool>> {
    // Simple 5x7 bitmap font using bool values
    match ch {
        'A' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
        ],
        'B' => vec![
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, false],
        ],
        'C' => vec![
            vec![false, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![false, true, true, true, true],
        ],
        'D' => vec![
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, false],
        ],
        'E' => vec![
            vec![true, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, true],
        ],
        'F' => vec![
            vec![true, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
        ],
        'G' => vec![
            vec![false, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, true, true, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        'H' => vec![
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
        ],
        'J' => vec![
            vec![false, false, true, true, true],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        'K' => vec![
            vec![true, false, false, false, true],
            vec![true, false, false, true, false],
            vec![true, false, true, false, false],
            vec![true, true, false, false, false],
            vec![true, false, true, false, false],
            vec![true, false, false, true, false],
            vec![true, false, false, false, true],
        ],
        'L' => vec![
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, true],
        ],
        'M' => vec![
            vec![true, true, false, true, true],
            vec![true, false, true, false, true],
            vec![true, false, true, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
        ],
        'N' => vec![
            vec![true, true, false, false, true],
            vec![true, false, true, false, true],
            vec![true, false, false, true, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
        ],
        'P' => vec![
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
        ],
        'Q' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, true, false, true],
            vec![true, false, false, true, false],
            vec![false, true, true, false, true],
        ],
        'R' => vec![
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, true, true, true, false],
            vec![true, false, true, false, false],
            vec![true, false, false, true, false],
            vec![true, false, false, false, true],
        ],
        'S' => vec![
            vec![false, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![false, true, true, true, false],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![true, true, true, true, false],
        ],
        'T' => vec![
            vec![true, true, true, true, true],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
        ],
        'U' => vec![
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        'V' => vec![
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, false, true, false],
            vec![false, true, false, true, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
        ],
        'W' => vec![
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![true, false, true, false, true],
            vec![true, false, true, false, true],
            vec![true, true, false, true, true],
            vec![true, false, false, false, true],
        ],
        'X' => vec![
            vec![true, false, false, false, true],
            vec![false, true, false, true, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, true, false, true, false],
            vec![true, false, false, false, true],
        ],
        'Y' => vec![
            vec![true, false, false, false, true],
            vec![false, true, false, true, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
        ],
        'Z' => vec![
            vec![true, true, true, true, true],
            vec![false, false, false, false, true],
            vec![false, false, false, true, false],
            vec![false, false, true, false, false],
            vec![false, true, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, true],
        ],
        '2' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![false, false, false, false, true],
            vec![false, false, true, true, false],
            vec![false, true, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, true],
        ],
        '3' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![false, false, false, false, true],
            vec![false, false, true, true, false],
            vec![false, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        '4' => vec![
            vec![false, false, true, true, false],
            vec![false, true, false, true, false],
            vec![true, false, false, true, false],
            vec![true, true, true, true, true],
            vec![false, false, false, true, false],
            vec![false, false, false, true, false],
            vec![false, false, false, true, false],
        ],
        '5' => vec![
            vec![true, true, true, true, true],
            vec![true, false, false, false, false],
            vec![true, true, true, true, false],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        '6' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, false],
            vec![true, false, false, false, false],
            vec![true, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        '7' => vec![
            vec![true, true, true, true, true],
            vec![false, false, false, false, true],
            vec![false, false, false, true, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
            vec![false, false, true, false, false],
        ],
        '8' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        '9' => vec![
            vec![false, true, true, true, false],
            vec![true, false, false, false, true],
            vec![true, false, false, false, true],
            vec![false, true, true, true, true],
            vec![false, false, false, false, true],
            vec![false, false, false, false, true],
            vec![false, true, true, true, false],
        ],
        _ => vec![
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
            vec![false, false, false, false, false],
        ],
    }
}

/// Create a minimal PNG file from RGB pixel data
fn create_png(width: usize, height: usize, pixels: &[u8]) -> Vec<u8> {
    // PNG signature
    let mut png: Vec<u8> = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    
    // IHDR chunk
    let ihdr_data: Vec<u8> = [
        (width >> 24) as u8, (width >> 16) as u8, (width >> 8) as u8, width as u8,
        (height >> 24) as u8, (height >> 16) as u8, (height >> 8) as u8, height as u8,
        8, // bit depth
        2, // color type (RGB)
        0, // compression
        0, // filter
        0, // interlace
    ].to_vec();
    
    append_chunk(&mut png, "IHDR", &ihdr_data);
    
    // IDAT chunk (compressed image data)
    // Create raw data with filter bytes
    let mut raw_data: Vec<u8> = Vec::new();
    for y in 0..height {
        raw_data.push(0); // Filter type: None
        for x in 0..width {
            let idx = (y * width + x) * 3;
            raw_data.push(pixels[idx]);
            raw_data.push(pixels[idx + 1]);
            raw_data.push(pixels[idx + 2]);
        }
    }
    
    // Compress with deflate (simple, no compression for simplicity)
    let compressed = deflate_compress(&raw_data);
    append_chunk(&mut png, "IDAT", &compressed);
    
    // IEND chunk
    append_chunk(&mut png, "IEND", &[]);
    
    png
}

/// Append a PNG chunk
fn append_chunk(png: &mut Vec<u8>, chunk_type: &str, data: &[u8]) {
    // Length (4 bytes)
    let len = data.len() as u32;
    png.push((len >> 24) as u8);
    png.push((len >> 16) as u8);
    png.push((len >> 8) as u8);
    png.push(len as u8);
    
    // Chunk type (4 bytes)
    png.extend_from_slice(chunk_type.as_bytes());
    
    // Data
    png.extend_from_slice(data);
    
    // CRC32
    let crc_data: Vec<u8> = chunk_type.as_bytes().iter().chain(data.iter()).cloned().collect();
    let crc = crc32(&crc_data);
    png.push((crc >> 24) as u8);
    png.push((crc >> 16) as u8);
    png.push((crc >> 8) as u8);
    png.push(crc as u8);
}

/// Simple CRC32 calculation
fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFFFFFF
}

/// Simple deflate compression (stored blocks)
fn deflate_compress(data: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::new();
    
    // zlib header
    result.push(0x78); // CMF
    result.push(0x01); // FLG (no compression)
    
    // Split into blocks of max 65535 bytes
    let mut offset = 0;
    while offset < data.len() {
        let remaining = data.len() - offset;
        let block_size = std::cmp::min(remaining, 65535);
        let is_final = offset + block_size >= data.len();
        
        // Block header
        result.push(if is_final { 0x01 } else { 0x00 }); // BFINAL, BTYPE=00 (stored)
        
        // LEN and NLEN
        result.push((block_size & 0xFF) as u8);
        result.push(((block_size >> 8) & 0xFF) as u8);
        result.push((block_size & 0xFF) as u8 ^ 0xFF);
        result.push(((block_size >> 8) & 0xFF) as u8 ^ 0xFF);
        
        // Data
        result.extend_from_slice(&data[offset..offset + block_size]);
        offset += block_size;
    }
    
    // Adler32 checksum
    let adler = adler32(data);
    result.push((adler >> 24) as u8);
    result.push((adler >> 16) as u8);
    result.push((adler >> 8) as u8);
    result.push(adler as u8);
    
    result
}

/// Adler32 checksum
fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for byte in data {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Base64 encode
fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_bytes();
    
    let mut result = String::new();
    let mut i = 0;
    
    while i < data.len() {
        let a = data[i] as u32;
        let b = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let c = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        
        let triple = (a << 16) | (b << 8) | c;
        
        result.push(ALPHABET[(triple >> 18) as usize] as char);
        result.push(ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        
        if i + 1 < data.len() {
            result.push(ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        
        if i + 2 < data.len() {
            result.push(ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        
        i += 3;
    }
    
    result
}