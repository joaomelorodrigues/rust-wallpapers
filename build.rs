fn main() {
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico").set("ProductName", "Rust Wallpapers").set("FileDescription", "Rust Wallpapers");
        resource.set_manifest_file("assets/windows.manifest");
        resource.compile().expect("the icon and the manifest go into the program");
    }
}
