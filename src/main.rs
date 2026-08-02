mod vec3;
mod color;
use vec3::{Vec3};
use color::write_color;
use color::Color;

let aspect_ratio = 16.0/9.9 as f64;
fn main() {
    let image_height = 256;
    let image_width = 256;



    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height{
        eprint!("\r Scanlines remaining: {} ", image_height-j);
        // std::thread::sleep(std::time::Duration::from_millis(20));
        for i in 0..image_width{

            let pixel_color = Color::new(i as f64 / (image_width-1) as f64, i as f64 / (image_width-1) as f64, 0 as f64);

            write_color(&pixel_color);

        }
    }

    eprint!("\rDone                            ");
}
