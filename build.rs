//! Adds the icon and version details to the Windows executable.

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "Realistic Winter & Snow Overhaul Snow Fix")
        .set(
            "FileDescription",
            "Realistic Winter & Snow Overhaul Snow Fix",
        )
        .set("CompanyName", "Nitoeus")
        .compile()
}
