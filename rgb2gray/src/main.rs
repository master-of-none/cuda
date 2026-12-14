use image::{GenericImageView, ImageReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let path = std::env::args()
    .nth(1)
    .unwrap_or_else(|| "photo.jpg".to_string());

  // Get image
  let img = ImageReader::open(&path)?.with_guessed_format()?.decode()?;

  // Shape pixel format
  let (w, h) = img.dimensions();
  println!("File: {path}");
  println!("Size: {w} x {h}");
  println!("Color: {:?}", img.color());

  // Normalise the image to RGB
  let rgb: image::RgbImage = img.to_rgb8();
  println!(
    "rgb: {} x  {} x 3 = {} bytes",
    rgb.width(),
    rgb.height(),
    rgb.as_raw().len()
  );

  let px = rgb.get_pixel(0, 0);
  println!("(0,0) = R: {} G:{} B: {}", px[0], px[1], px[2]);

  let raw = rgb.as_raw();
  println!("First 12 bytes: {:?}", &raw[..raw.len().min(12)]);
  Ok(())
}
