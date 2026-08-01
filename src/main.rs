mod vec3;
mod color;
use vec3::{Vec3};

fn main() {
    let image_height = 256;
    let image_width = 256;


    let f = Vec3::new(1.0,2.0,3.0);


    eprint!("{}\n", f);

    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height{
        eprint!("\r Scanlines remaining: {} ", image_height-j);
        // std::thread::sleep(std::time::Duration::from_millis(20));
        for i in 0..image_width{
            let r = i as f64 / (image_width-1) as f64;
            let g = j as f64 / (image_height) as f64;
            let b = 0.0;

            let ir = (255.999 * r) as i32;
            let ig = (255.999* g) as i32;
            let ib = (255.999*b) as i32;


            println!("{} {} {}", ir,ig,ib);
        }
    }

    eprint!("\rDone             ");
}
