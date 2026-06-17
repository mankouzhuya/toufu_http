fn main() {
    // Print cargo:rerun-if-changed for static files
    println!("cargo:rerun-if-changed=static/");
    
    // For GUI version on Windows, set subsystem to "windows" to hide console
    // Check if "gui" feature is enabled via environment variable
    if std::env::var("CARGO_FEATURE_GUI").is_ok() {
        println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
        println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");
    }
}