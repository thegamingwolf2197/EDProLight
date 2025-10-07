fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=EDProLight.ico");

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_resource_file("app.rc");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Icon embedding failed: {e}");
        }
    }
}
