use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufWriter;

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 {
        println!("Usage: {} <file>", args[0]);
        std::process::exit(2);
    }
    let file = &args[1];
    let image = rawler::decode_file(file).unwrap();

    let bl = &image.blacklevel.levels[0];
    let blacklevel = bl.n as f64 / bl.d as f64;
    let whitelevel = image.whitelevel.0[0] as f64;
    let range = whitelevel - blacklevel;

    // Write out the image as a grayscale PPM
    let mut f = BufWriter::new(File::create(format!("{}.ppm",file)).unwrap());
    let preamble = format!("P6 {} {} {}\n", image.width, image.height, 65535).into_bytes();
    f.write_all(&preamble).unwrap();
    if let rawler::RawImageData::Integer(data) = image.data {
        for pix in data {
            // Scale pixel from sensor range to 0-65535
            let val = (pix as f64 - blacklevel).max(0.0);
            let scaled = ((val / range) * 65535.0).min(65535.0) as u16;
            // Do an extremely crude "demosaic" by setting R=G=B
            let pixhigh = (scaled>>8) as u8;
            let pixlow  = (scaled&0x0ff) as u8;
            f.write_all(&[pixhigh, pixlow, pixhigh, pixlow, pixhigh, pixlow]).unwrap()
        }
    } else {
        eprintln!("Don't know how to process non-integer raw files");
    }
}
