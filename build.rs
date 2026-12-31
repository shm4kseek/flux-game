fn main() {
    println!("cargo:rerun-if-changed=assets/Flux.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/Flux.ico")
            .set("ProductName", "Flux")
            .compile()
            .unwrap();
    }
}
