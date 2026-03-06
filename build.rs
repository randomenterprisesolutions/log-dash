use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.svg");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = std::env::var("OUT_DIR").unwrap();

    let svg_path = PathBuf::from(&manifest_dir).join("assets/icon.svg");
    let svg_data = std::fs::read(&svg_path).expect("Failed to read assets/icon.svg");

    // Parse the SVG
    let opt = resvg::usvg::Options::default();
    let tree =
        resvg::usvg::Tree::from_data(&svg_data, &opt).expect("Failed to parse assets/icon.svg");

    // --- Window icon: render at 256×256, save raw RGBA bytes ---
    let rgba = render_svg(&tree, 256);
    let rgba_path = PathBuf::from(&out_dir).join("icon.rgba");
    std::fs::write(&rgba_path, &rgba).expect("Failed to write OUT_DIR/icon.rgba");

    // Platform-specific bundle icons
    #[cfg(target_os = "macos")]
    generate_icns(&manifest_dir, &tree);

    #[cfg(target_os = "windows")]
    generate_ico_and_embed(&manifest_dir, &out_dir, &tree);
}

/// Render the SVG tree into a `size × size` RGBA buffer.
fn render_svg(tree: &resvg::usvg::Tree, size: u32) -> Vec<u8> {
    let sx = size as f32 / tree.size().width();
    let sy = size as f32 / tree.size().height();
    let transform = resvg::tiny_skia::Transform::from_scale(sx, sy);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
    resvg::render(tree, transform, &mut pixmap.as_mut());

    // tiny_skia stores pre-multiplied alpha; convert to straight alpha for iced.
    let mut out = pixmap.data().to_vec();
    for px in out.chunks_mut(4) {
        let a = px[3] as f32 / 255.0;
        if a > 0.0 && a < 1.0 {
            px[0] = (px[0] as f32 / a).min(255.0) as u8;
            px[1] = (px[1] as f32 / a).min(255.0) as u8;
            px[2] = (px[2] as f32 / a).min(255.0) as u8;
        }
    }
    out
}

/// Save a raw RGBA buffer as a PNG file.
#[cfg(target_os = "macos")]
fn save_png(path: &PathBuf, rgba: &[u8], width: u32, height: u32) {
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
}

/// Build `assets/icon.icns` from the SVG using macOS `iconutil`.
/// Also generates `assets/icon.icns` for use with cargo-bundle.
#[cfg(target_os = "macos")]
fn generate_icns(manifest_dir: &str, tree: &resvg::usvg::Tree) {
    // Required iconset entries: (pixel size, filename)
    let sizes: &[(u32, &str)] = &[
        (16, "icon_16x16.png"),
        (32, "icon_16x16@2x.png"),
        (32, "icon_32x32.png"),
        (64, "icon_32x32@2x.png"),
        (128, "icon_128x128.png"),
        (256, "icon_128x128@2x.png"),
        (256, "icon_256x256.png"),
        (512, "icon_256x256@2x.png"),
        (512, "icon_512x512.png"),
        (1024, "icon_512x512@2x.png"),
    ];

    let iconset_dir = PathBuf::from(manifest_dir).join("assets/icon.iconset");
    std::fs::create_dir_all(&iconset_dir).unwrap();

    for &(size, name) in sizes {
        let rgba = render_svg(tree, size);
        save_png(&iconset_dir.join(name), &rgba, size, size);
    }

    let icns_path = PathBuf::from(manifest_dir).join("assets/icon.icns");
    let status = std::process::Command::new("iconutil")
        .args([
            "-c",
            "icns",
            iconset_dir.to_str().unwrap(),
            "-o",
            icns_path.to_str().unwrap(),
        ])
        .status();

    // Clean up the temporary iconset directory regardless of outcome
    std::fs::remove_dir_all(&iconset_dir).ok();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:warning=Generated assets/icon.icns for macOS bundle");
        }
        _ => {
            println!("cargo:warning=iconutil not available – assets/icon.icns was not generated");
        }
    }
}

/// Build `assets/icon.ico` from the SVG and embed it into the Windows PE binary.
#[cfg(target_os = "windows")]
fn generate_ico_and_embed(manifest_dir: &str, out_dir: &str, tree: &resvg::usvg::Tree) {
    // ICO supports multiple resolutions; include the standard Windows set.
    let sizes: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for &size in sizes {
        let rgba = render_svg(tree, size);
        let image = ico::IconImage::from_rgba_data(size, size, rgba);
        icon_dir
            .add_entry(ico::IconDirEntry::encode(&image).expect("Failed to encode ICO entry"));
    }

    // Write to OUT_DIR (build artefact) and also to assets/ for cargo-bundle.
    let ico_out = PathBuf::from(out_dir).join("icon.ico");
    let ico_assets = PathBuf::from(manifest_dir).join("assets/icon.ico");
    for path in &[&ico_out, &ico_assets] {
        let file = std::fs::File::create(path).expect("Failed to create .ico file");
        icon_dir.write(file).expect("Failed to write .ico file");
    }

    // Embed the icon into the Windows PE binary (shows in Explorer & taskbar).
    let mut res = winres::WindowsResource::new();
    res.set_icon(ico_out.to_str().unwrap());

    // Embed version metadata into the PE VERSIONINFO resource.
    let version = std::env::var("CARGO_PKG_VERSION")
        .expect("CARGO_PKG_VERSION must be set by Cargo during build");
    res.set("FileVersion", &version);
    res.set("ProductVersion", &version);
    res.set("ProductName", "Log Dashboard");
    res.set(
        "FileDescription",
        "A minimalistic dashboard for analyzing logs",
    );

    if let Err(e) = res.compile() {
        println!("cargo:warning=winres: could not embed icon into .exe: {e}");
    } else {
        println!("cargo:warning=Embedded icon.ico and version {version} into Windows binary");
    }
}
