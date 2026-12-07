
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "Czent");
        res.set("ProductName", "Czent Client");
        res.set("FileDescription", "Czent Client");
        res.set("LegalCopyright", "© 2026 Czent");
        res.set("OriginalFilename", "CzentClient.exe");
        res.set("InternalName", "CzentClient");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
