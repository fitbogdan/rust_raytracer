use crate::vec3::Vec3;
use crate::interval::Interval;
/*
In C++, an include is basically a preprocessing copy paste of the header file inside the file you included it in.

In rust, basically you need to add mod vec3; somewhere, to add it to the list of things that will compile (The crate)

Basically all that use does is it lets you shorten its name,

Otherwise, once added a mod vec3; in the main, you can call it always with crate::vec3::Vec3
*/



pub type Color = Vec3; //Basically, using color = vec3 in c++

pub fn linear_to_gamma(linear_color_component: f64) -> f64{
    if linear_color_component > 0.0{
        return linear_color_component.sqrt();
    }

    return 0.0;
}

pub fn write_color(pixel_color: &Color){
    let mut r = pixel_color.x();
    let mut g = pixel_color.y();
    let mut b = pixel_color.z();

    r = linear_to_gamma(r);
    g = linear_to_gamma(g);
    b = linear_to_gamma(b);

    /*
        We are moving into gamma 2,
        Because human eyes are more attuned to changes in darker color,
        Our monitors apply some processing to the colours, displaying them in an unlinear way (How our eyes see)

        So that means simply that moving these to gamma 2 (square rooting) will make the colors more accurate because
        The monitor expects this.

    */



    let intensity = Interval::new(0.0, 0.999);

    let rbyte = (255.999 * intensity.clamp(r)) as i32;
    let gbyte = (255.999 * intensity.clamp(g)) as i32;
    let bbyte = (255.999 * intensity.clamp(b    )) as i32;

    println!("{} {} {}", rbyte, gbyte, bbyte);
}