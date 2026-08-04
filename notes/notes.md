# Acnee removal:


Note the two PNG's with acnee in them.

The only change is this:

Before fix:

```rs
fn ray_color(r: Ray, depth: i32 ,world_obj:&dyn Hittable) -> Color{

    ...
    let mut rec = HitRecord::new();
    if world_obj.hit(r,Interval::new(0.0,infinity),&mut rec){
            let direction = random_on_hemisphere(rec.normal);
            return Color::new(1.0,0.0,0.0)*Self::ray_color(Ray::new(&rec.p, &direction), depth-1, world_obj); //Bouncing
    }

    ...
}
```


After fix:


```rs
fn ray_color(r: Ray, depth: i32 ,world_obj:&dyn Hittable) -> Color{

    ...
    let mut rec = HitRecord::new();
    if world_obj.hit(r,Interval::new(0.001,infinity),&mut rec){
            let direction = random_on_hemisphere(rec.normal);
            return Color::new(1.0,0.0,0.0)*Self::ray_color(Ray::new(&rec.p, &direction), depth-1, world_obj); //Bouncing
    }

    ...
}
```


This is because sometimes, with floating point numbers there is a small error, which causes the new recursed rays to be slightly off from the surface.

If the ray is bellow the surface, then the ray might re intersect with the surface again,

So the function will find closest hit to be with t = 0.0000000000001

Which causes the acnee