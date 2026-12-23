use bevy_asset::RenderAssetUsages;
use bevy_image::{CompressedImageFormats, Image, ImageFormat, ImageSampler, ImageType};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn gather(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for file in fs::read_dir(path)? {
        let file = file?;
        if file.file_type()?.is_dir() {
            gather(&file.path(), files)?;
        } else if file.file_type()?.is_file()
            && file.path().extension().is_some_and(|ext| ext == "png")
        {
            files.push(file.path());
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut files = Vec::new();
    gather(Path::new("../assets"), &mut files)?;
    files.sort();
    out.write_all(&(files.len() as u32).to_le_bytes())?;
    for path in files {
        let data = fs::read(&path)?;
        let image = Image::from_buffer(
            &data,
            ImageType::Format(ImageFormat::Png),
            CompressedImageFormats::empty(),
            true,
            ImageSampler::Default,
            RenderAssetUsages::default(),
        )
        .unwrap();
        let name = path.to_str().unwrap().as_bytes();
        out.write_all(&(name.len() as u32).to_le_bytes())?;
        out.write_all(name)?;
        out.write_all(&image.width().to_le_bytes())?;
        out.write_all(&image.height().to_le_bytes())?;
        out.write_all(image.data.as_ref().unwrap())?;
    }
    for i in 0..256u32 {
        let mut bytes = b"farbfeld".to_vec();
        bytes.extend_from_slice(&(1 + i % 7).to_be_bytes());
        bytes.extend_from_slice(&(1 + i % 9).to_be_bytes());
        bytes.extend((0..(1 + i % 7) * (1 + i % 9) * 8).map(|j| (17 * i + 31 * j) as u8));
        let image = Image::from_buffer(
            &bytes,
            ImageType::Extension("FF"),
            CompressedImageFormats::empty(),
            false,
            ImageSampler::nearest(),
            RenderAssetUsages::MAIN_WORLD,
        )
        .unwrap();
        out.write_all(image.data.as_ref().unwrap())?;
    }
    out.flush()
}
