// build.rs
fn main() {
    println!("cargo:rerun-if-changed=assets/apple-music.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/apple-music.ico")
            .set("ProductName", "Apple Music Re-Maked")
            .set("FileDescription", "Apple Music Re-Maked");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
