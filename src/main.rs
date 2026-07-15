use image::{AnimationDecoder, ImageFormat, ImageReader};
use image_hasher::{HashAlg, HasherConfig};
use std::env;
use std::fs::File;
use std::io::Cursor;
use std::io::prelude::*;

const HEX: &[u8; 16] = b"0123456789abcdef";

fn main() {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut f = File::open(filename.clone()).unwrap();

    let mut buffer = Vec::new();
    f.read_to_end(&mut buffer).unwrap();

    let format = image::guess_format(&buffer).unwrap();

    if format == ImageFormat::Gif {
        let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(buffer)).unwrap();
        let first_frame = decoder.into_frames().next().unwrap().unwrap();
        buffer = first_frame.into_buffer().to_vec();
    }

    let image = ImageReader::new(Cursor::new(buffer))
        .with_guessed_format()
        .ok()
        .unwrap()
        .decode()
        .ok()
        .unwrap();

    let hasher = HasherConfig::with_bytes_type::<[u8; 8]>()
        .hash_size(8, 8)
        .hash_alg(HashAlg::Mean)
        .preproc_dct()
        .to_hasher();

    let hash = hasher.hash_image(&image).into_inner();

    let mut hex = String::with_capacity(hash.len() * 2);
    for &b in &hash {
        hex.push(char::from(HEX[usize::from(b >> 4)]));
        hex.push(char::from(HEX[usize::from(b & 0x0f)]));
    }

    println!("Image hash: {:}", hex);
}
