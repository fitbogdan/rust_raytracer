use crate::hittable::{Hittable,HitRecord};
use crate::color::Color;
use crate::ray::{Ray};
use std::rc::Rc;
use crate::vec3::{random_unit_vector, Vec3, reflect,dot,unit_vector};

pub trait Material{
    fn scatter(&self, r_in: Ray, rec: &HitRecord, attenuation:&mut Color, scattered:&mut Ray) -> bool;
}

pub struct Lambertian{
    albedo: Color,
}

impl Lambertian{
    pub fn new(alb: Color) -> Lambertian{
        Lambertian{albedo: alb}
    }
}

impl Default for Lambertian{
    fn default() -> Lambertian{
        Lambertian{albedo: Color::new(0.0,0.0,0.0)}
    }
}

impl Material for Lambertian{

    fn scatter(&self, r_in: Ray, rec: &HitRecord, attenuation:&mut Color, scattered:&mut Ray) -> bool{

        //Generate random lambertian distribution circle center (With the normal)

        //With the random unit vector, we create a random point where the ray will be scattered.
        //Then we note the albedo (attenuation), which depends on the material

        //So how much light is absorbed by the material after the ray impacts it,
        //So we know how much color to give it for the next hit
        let mut scatter_direction = rec.normal + random_unit_vector();


        //Small chance that the generated random vector ~= with the normal
        //Which will create calculation errors later.
        if scatter_direction.near_zero()    {
            scatter_direction = rec.normal;
        }


        *scattered = Ray::new(&rec.p,&scatter_direction);
        *attenuation = self.albedo;

        //For example a more matte material might have a lower albedo, while a more reflective one a higher albedo

        return true;
    }
}

pub struct Metal{
    albedo: Color,
    fuzz: f64,
}

impl Metal{
    pub fn new(alb: Color, fuzz: f64) -> Metal{
        Metal{albedo: alb, fuzz: (if fuzz < 1.0 { fuzz } else {1.0})}
    }
}

impl Material for Metal{

    fn scatter(&self, r_in: Ray, rec: &HitRecord, attenuation:&mut Color, scattered:&mut Ray) -> bool{
        let mut reflected = reflect(r_in.direction(), rec.normal);
        reflected = unit_vector(&reflected) + (self.fuzz * random_unit_vector());
        *scattered = Ray::new(&rec.p, &reflected);
        *attenuation = self.albedo;
        return dot(&scattered.direction(), &rec.normal) > 0.0;
    }
}