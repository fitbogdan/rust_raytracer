mod vec3;
mod color;
use vec3::{Vec3};
use color::write_color;
use color::Color;

// let aspect_ratio = 16.0/9.9 as f64;

fn ray_color(r: Ray) -> Color{
    Color::new(0,0,0)
}

fn main() {
    //Image

    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400 as i32;
    let image_height = (image_width / aspect_ratio) as i32;
    image_height = (image_height < 1) ? 1 : image_height;

    //Camera
    let focal_length = 1.0; //The mathematical z axis distance from camera to viewport
    let viewport_height = 2.0;
    let viewport_width = viewport_height * ((image_width as f64) / (image_height as f64));

    let camera_center = Point3::new(0,0,0);

    //Vectors across the viewport: horizontal edge & vertical edge
    let viewport_u = Vec3::new(viewport_width,0,0);
    let viewport_v = Vec3::new(0,-viewport_height,0);

    //Horizontal and vertical delta vectors (Distance from pixel to pixel)
    let pixel_delta_u = viewport_u / image_width;
    let pixel_delta_v = viewport_v / image_height;

    //Location of the upper left pixel, in 3D
    let viewport_upper_left = 
    camera_center    //(0,0,0)
    - focal_length   //Go towards the viewport
    - (viewport_v/2) //  We are at the middle, so we decrease half the height, to get to the top,
    - (viewport_u/2);//Same here


    let pixel00loc = viewport_upper_left + 0.5*(pixel_delta_u + pixel_delta_v);



    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height{
        eprint!("\r Scanlines remaining: {} ", image_height-j);
        // std::thread::sleep(std::time::Duration::from_millis(20));
        for i in 0..image_width{

            let pixel_center = pixel00loc + (i*pixel_delta_u) + (j*pixel_delta_v);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(camera_center, pixel_center);
            // let pixel_color = Color::new(i as f64 / (image_width-1) as f64, i as f64 / (image_width-1) as f64, 0 as f64);
            let pixel_color = ray_color(r);

            write_color(&pixel_color);

        }
    }

    eprint!("\rDone                            ");
}
