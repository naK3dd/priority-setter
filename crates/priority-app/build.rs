#[cfg(windows)]
fn main() {
    use image::imageops::{self, FilterType};
    use image::{ImageFormat, RgbaImage};
    use std::env;
    use std::fs;
    use std::io::Cursor;
    use std::path::PathBuf;

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon_webp = manifest_dir.join("../../assets/icons/app.webp");
    println!("cargo:rerun-if-changed={}", icon_webp.display());

    if !icon_webp.exists() {
        panic!("Missing application icon at {}", icon_webp.display());
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_path = out_dir.join("priority-setter.ico");
    let rc_path = out_dir.join("priority-setter.rc");

    // 1. Decode WebP and normalize to a square RGBA canvas (transparent letterbox if non-square)
    let src = image::open(&icon_webp)
        .expect("failed to decode assets/icons/app.webp")
        .into_rgba8();
    let (w, h) = src.dimensions();
    let side = w.max(h);
    let square = if w == h {
        src
    } else {
        let mut canvas = RgbaImage::new(side, side);
        let ox = ((side - w) / 2) as i64;
        let oy = ((side - h) / 2) as i64;
        imageops::overlay(&mut canvas, &src, ox, oy);
        canvas
    };

    // 2. Encode multi-resolution PNG-compressed ICO frames for all Windows 10/11 DPI scales
    const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(SIZES.len());
    for size in SIZES {
        let resized = imageops::resize(&square, size, size, FilterType::Lanczos3);
        let mut png_bytes = Vec::new();
        resized
            .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
            .expect("failed to encode PNG ICO frame");
        frames.push((size, png_bytes));
    }

    write_ico(&ico_path, &frames).expect("failed to write priority-setter.ico");

    // 3. Generate Win32 .rc file with Resource ID 1 (matches GPUI's LoadImageW(..., 1, IMAGE_ICON))
    //    plus VERSIONINFO metadata for Explorer, Task Manager, and UAC prompts.
    let ico_rc_path = ico_path.to_string_lossy().replace('\\', "/");
    let rc_contents = format!(
        r#"1 ICON "{ico_rc_path}"

1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Priority Setter"
            VALUE "FileDescription", "Windows CPU Priority Manager"
            VALUE "FileVersion", "0.1.0.0"
            VALUE "InternalName", "priority-setter"
            VALUE "OriginalFilename", "priority-setter.exe"
            VALUE "ProductName", "Priority Setter"
            VALUE "ProductVersion", "0.1.0.0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );

    fs::write(&rc_path, rc_contents).expect("failed to write priority-setter.rc");
    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_optional()
        .expect("failed to compile Windows icon/version resources");
}

#[cfg(windows)]
fn write_ico(path: &std::path::Path, frames: &[(u32, Vec<u8>)]) -> std::io::Result<()> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(path)?;
    let count = frames.len() as u16;

    // ICONDIR header (6 bytes)
    file.write_all(&0u16.to_le_bytes())?; // reserved
    file.write_all(&1u16.to_le_bytes())?; // type: 1 = ICO
    file.write_all(&count.to_le_bytes())?;

    // ICONDIRENTRY table (16 bytes * count)
    let mut offset: u32 = 6 + (frames.len() as u32) * 16;
    for (size, data) in frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        file.write_all(&[dim, dim, 0, 0])?; // width, height, color_count, reserved
        file.write_all(&1u16.to_le_bytes())?; // planes
        file.write_all(&32u16.to_le_bytes())?; // bit_count
        file.write_all(&(data.len() as u32).to_le_bytes())?;
        file.write_all(&offset.to_le_bytes())?;
        offset += data.len() as u32;
    }

    // PNG frame payloads
    for (_, data) in frames {
        file.write_all(data)?;
    }

    Ok(())
}

#[cfg(not(windows))]
fn main() {}
