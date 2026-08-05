use crate::hittable::{Hittable,HitRecord};
use crate::color::Color;
use crate::ray::{Ray};
use std::rc::Rc;
use crate::vec3::{random_unit_vector, Vec3, reflect,dot,unit_vector, refract};
use crate::common::{random_double};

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
pub struct Dielectric{
    // Refractive index in vacuum or air, or the ratio of the material's refractive index over
    // the refractive index of the enclosing media
    refraction_index: f64,
}

impl Dielectric{
    pub fn new(refraction_index: f64) -> Dielectric{
        Dielectric{refraction_index}
    }
    pub fn reflectance(cosine: f64, refraction_index: f64) -> f64{
        let mut r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
        r0 = r0*r0;
        return r0 + (1.0-r0)*(1.0-cosine).powi(5);
    }
}

impl Material for Dielectric{
    fn scatter(&self, r_in: Ray, rec: &HitRecord, attenuation:&mut Color, scattered:&mut Ray) -> bool{
        *attenuation = Color::new(1.0,1.0,1.0);
        let ri: f64 = if rec.front_face  {1.0/self.refraction_index} else {self.refraction_index};
        let unit_direction: Vec3 = unit_vector(&r_in.direction());

        let cos_theta:f64 = dot(&-unit_direction, &rec.normal).min(1.0);
        let sin_theta: f64 = (1.0 - cos_theta*cos_theta).sqrt();

        let cannot_refract: bool = ri * sin_theta > 1.0;

        let mut direction = Vec3::new(0.0,0.0,0.0);

        if cannot_refract || Self::reflectance(cos_theta, ri) > random_double() {
            direction = reflect(unit_direction, rec.normal);
        }

        else{
            direction = refract(unit_direction, rec.normal, ri);
        }



        // let refracted: Vec3 = refract(unit_direction, rec.normal, ri);

        *scattered = Ray::new(&rec.p, &direction);
        return true;
    }
}