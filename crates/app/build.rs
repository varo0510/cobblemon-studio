//! El icono y los datos que enseña Windows del ejecutable.
fn main() {
    println!("cargo:rerun-if-changed=icono/icon.ico");
    println!("cargo:rerun-if-env-changed=ESTUDIO_FICHA");
    println!("cargo:rerun-if-env-changed=ESTUDIO_CLAVE");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("icono/icon.ico").set("ProductName", "Cobblemon Studio").set("FileDescription", "Cobblemon Studio");
        r.compile().expect("el icono del ejecutable");
    }
}
