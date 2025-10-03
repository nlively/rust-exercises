use num::Complex;
use std::str::FromStr;
use image::ColorType;
use image::png::PNGEncoder;
use std::fs::File;
use std::env;
use std::time::SystemTime;

// fn square_loop(mut x: f64) {
//     loop {
//         x = x * x;
//     }
// }

// fn square_add_loop(c: f64) {
//     let mut x = 0.0;
//     loop {
//         x = x * x + c;
//     }
// }

// fn complex_square_add_loop(c: Complex<f64>) {
//     // re is the real portion of the number, and im is the imaginary portion of the number
//     let mut z = Complex { re: 0.0, im: 0.0 };
//     loop {
//         z = z * z + c;
//     }
// }

/// Try to determine if `c` is in the Mendelbrot set, using at most `limit`
/// iterations to decide. 
/// If `c` is not a member, return `Some(i)`, where `i` is the number of
/// iterations it took for `c` to leave the circle of radius 2 centered
/// on the origin. If `c` seems to be a member (more precisely, if we
/// reached the iteration limit without being able to prove that `c` is
/// not a member), return `None`
fn escape_time(c: Complex<f64>, limit: usize) -> Option<usize> {
    let mut z = Complex { re: 0.0, im: 0.0 };
    for i in 0..limit {
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
        z = z * z + c;
    }

    None
}

/// Parse the string `s` as a coordinate pair, like "400x600" or "1.0,0.5".
///
/// Specifically, `s` should have the form <left><sep><right>, where <sep>
/// is the character given by the `separator` argument, and <left> and <right>
/// are both strings that can be parsed by `T::from_str`. `separator` must be 
/// an ASCII characer.
///
/// If `s` has the proper form, return `Some<(x, y)>`. If it doesn't parse
/// correctly, return `None`.
fn parse_pair<T: FromStr>(s: &str, separator: char) -> Option<(T, T)> {
    match s.find(separator) {
        None => None,
        Some(index) => {
            match (T::from_str(&s[..index]), T::from_str(&s[index + 1..])) {
                (Ok(l), Ok(r)) => Some((l, r)),
                _ => None
            }
        }
    }
}

/// Parse a pair of floating-point numbers separated by a comma as a complex number.
fn parse_complex(s: &str) -> Option<Complex<f64>> {
    match parse_pair(s, ',') {
        Some((re,im)) => Some(Complex { re, im }),
        None => None
    }
}

#[test]
fn test_parse_complex() {
    assert_eq!(parse_complex("1.25,-0.0625"), Some(Complex { re: 1.25, im: -0.0625 }));
    assert_eq!(parse_complex(",-0.0625"), None);
}

#[test]
fn test_parse_pair() {
    assert_eq!(parse_pair::<i32>("", ','), None);
    assert_eq!(parse_pair::<i32>("10,", ','), None);
    assert_eq!(parse_pair::<i32>(",10", ','), None);
    assert_eq!(parse_pair::<i32>("10,20", ','), Some(10,20));
    assert_eq!(parse_pair::<i32>("10,20xy", ','), None);
    assert_eq!(parse_pair::<i32>("0.5x", 'x'), None);
    assert_eq!(parse_pair::<i32>("0.5x1.5", 'x'), Some(0.5, 1.5));
}

/// Given the row and column of a pixel in the output image,
/// return the corresponding point on the complex plane.
///
/// `bounds` is a pair giving the width and height of the image in pixels.
/// `pixel` is a (column, row) pair indicating a particular pixel in that image.
/// The `upper_left` and `lower_right` parameters are points on the complex plane
/// designating the area our image covers.
fn pixel_to_point(bounds: (usize, usize),
                  pixel: (usize, usize),
                  upper_left: Complex<f64>,
                  lower_right: Complex<f64>)
                  -> Complex<f64>
{
    // again, can we destructure like this in rust?
    let (x, y) = pixel;
    let (img_width, img_height) = bounds; // or we could say (bounds.0, bounds.1) on the right side of assignment operator, i think

    let (width, height) = (lower_right.re - upper_left.re, upper_left.im - lower_right.im);
    Complex { 
        re: upper_left.re + x as f64 * width / img_width as f64,
        im: upper_left.im - y as f64 * height / img_height as f64      
        // Why subtraction here? pixel.1 increases as we go down,
        // but the imaginary component increases as we go up.
    }
}

#[test]
fn test_pixel_to_point() {
    assert_eq!(
        pixel_to_point(
            (100, 200), 
            (25, 175), 
            Complex { re: -1.0, im: 1.0 }, 
            Complex { re: 1.0, im: -1.0}
        ),
        Complex { re: -0.5, im: -0.75 }
    );
}

/// Render a rectangle of the Mandelbrot set into a buffer of pixels.
///x
/// The `bounds` argument gives the width and height of the buffer `pixels`,
/// which holds one grayscale pixel per byte. The `upper_left` and `lower_right`
/// arguments specify points on the complex plane corresponding to the upper-
/// left and lower-right corners of the pixel buffer
fn render(pixels: &mut [u8], bounds: (usize, usize), upper_left: Complex<f64>, lower_right: Complex<f64>) {
    // can we destructure like this? or is it wishful thinking
    let (width, height) = bounds;
    assert!(pixels.len() == width * height);

    // top-to-bottom loop
    for row in 0..height {
        // left-to-right loop
        for column in 0..width {
            // plot the point on the graph for the given pixel
            let point = pixel_to_point(bounds, (column, row), upper_left, lower_right);

            // modify the pixel with the appropriate grayscale value from the algorithm
            pixels[row*width + column] = match escape_time(point, 255) {
                None => 0,
                Some(count) => 255 - count as u8
            };
        }
    }
}

/// Write the buffer `pixels`, whose dimensions are given by
/// `bounds`, to the file named `filename`.
fn write_image(filename: &str, pixels: &[u8], bounds: (usize, usize)) -> Result<(), std::io::Error> {
    let output = File::create(filename)?;

    let encoder = PNGEncoder::new(output);
    encoder.encode(
        pixels,
        bounds.0 as u32, bounds.1 as u32,
        ColorType::Gray(8))?;

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // validate the command-line args
    if args.len() != 6 {
        let program = &args[0];
        eprintln!("Usage: {} FILE THREADS PIXELS UPPERLEFT LOWERRIGHT", *program);
        eprintln!("Example: {} mandel.png $(nproc) 1000x750 -1.20,0.35 -1,0.20", *program);
        std::process::exit(1);
    }

    // parse the image width and height from command-line args
    let filename = &args[1];
    let threads: usize;
    
    match usize::from_str(&args[2]) {
        Ok(t) => threads = t,
        _ => {
            eprintln!("Cannot parse threads from command line args");
            std::process::exit(1);
        }
    }
    
    let bounds = parse_pair(&args[3], 'x').expect("error parsing image dimensions");
    let img_width = bounds.0;
    let img_height = bounds.1;

    // ???
    let upper_left = parse_complex(&args[4]).expect("error parsing upper left corner point");
    let lower_right = parse_complex(&args[5]).expect("error parsing lower right corner point");

    // create a buffer containing all the pixels in the image, each initialized to 0.
    // ultimately, 0 will be replaced with a grayscale value when we render.
    let mut pixels = vec![0; img_width * img_height];

    // define number of threads, which is the level of concurrency we will use.
    // TODO: how do we tailor this dynamically to the # of cores on the executing machine?
    // let threads = 8;

    // divide the rows in the image by the number of threads and add 1 to avoid lossiness when 
    // there's a nonzero remainder
    let rows_per_band = img_height / threads + 1;

    let start = SystemTime::now();

    {
        // chunk the `pixels` buffer out into mutable, non-overlapping slices comprising the
        // entire image.
        let bands: Vec<&mut [u8]> = pixels.chunks_mut(rows_per_band * img_width).collect();
        crossbeam::scope(|spawner| {
            // `into_iter()` gives each iteration of the loop body exclusive ownership of
            // one band, ensuring that only one thread can write to it at a time.
            for (i, band) in bands.into_iter().enumerate() {
                let top = rows_per_band * i;
                let segment_height = band.len() / img_width;
                let band_bounds = (img_width, segment_height);
                let band_upper_left = pixel_to_point(bounds, (0, top), upper_left, lower_right);
                let band_lower_right = pixel_to_point(bounds, (img_width, top + segment_height), upper_left, lower_right);

                spawner.spawn(move |_| {
                    render(band, band_bounds, band_upper_left, band_lower_right);
                });
            }
        }).unwrap();
    }

    // render(&mut pixels, bounds, upper_left, lower_right);

    write_image(filename, &pixels, bounds).expect("error writing PNG file");

    match start.elapsed() {
        Ok(elapsed) => println!("Job took {} seconds with {} thread(s).", elapsed.as_secs(), threads),
        Err(e) => eprintln!("Error calculating time {e:?}")
    }
}
