# Rust Raytracer

A physically-based raytracer built from scratch in Rust, following the progression of Peter Shirley's *Ray Tracing in One Weekend*. Learned through the book's reference C++ implementation, then rebuilt from the ground up in Rust — trading virtual inheritance for trait objects, `shared_ptr`-managed polymorphism for Rust's ownership-checked `Box<dyn Trait>` / `Rc<dyn Trait>`, and operator overloading via Rust's operator traits.

![Final render](https://github.com/user-attachments/assets/1dfeb237-4a67-4f81-8f8d-0c2f8aaaf2e7)

## Overview

This is a CPU raytracer capable of rendering spheres with configurable materials, a movable/adjustable camera, depth of field, and anti-aliasing — above you can see the "final scene" render above: hundreds of randomly generated spheres across matte, metal, and glass materials.

Beyond the render itself (with its mathematical challenges), this was primarily an exercise in translating C++ object-oriented patterns into Rust.

## Features

- **Struct + trait–based object model** — a `HittableList` holds any type implementing the `Hittable` trait, producing polymorphism similar to C++ inheritance without a class hierarchy.
- **Movable camera** with adjustable field of view.
- **Adjustable focus** via a mathematical "defocus disk" — ray directions are randomized within a disk around the camera origin to produce realistic depth-of-field blur.
- **Anti-aliasing** through per-pixel supersampling, with samples-per-pixel configurable directly on the `Camera` struct.
- **Configurable materials:**
  - **Matte (Lambertian)** — diffuse reflection
  - **Metal** — specular reflection with an adjustable fuzz factor
  - **Glass / Water (Dielectric)** — refraction with a configurable index of refraction

## What I Learned

- **Traits instead of inheritance** — Rust splits what C++ classes weld together (data, behavior, encapsulation, inheritance) and drops inheritance entirely. `Hittable` and `Material` are traits.
- **`Copy` vs. ownership in practice** — `Vec3` is a 24-byte `Copy` struct (three `f64`s), so it behaves like a plain value type with none of Rust's ownership friction. The friction shows up once objects need to be *shared*: `HitRecord` lost its `Copy` and had to become `Clone`.
- **Trait objects as the C++ smart-pointer equivalent** — `Box<dyn Hittable>` for owned polymorphic geometry and `Rc<dyn Material>` for shared, reference-counted materials map directly onto the book's `unique_ptr`/`shared_ptr`.
- **Operator overloading via traits** (`Add`, `Sub`, `Mul`, `Div`, `Neg`, `AddAssign`, `SubAssign`, `DivAssign`) to give `Vec3` the same `+`/`-`/`*` usage style as the book's C++ `operator` overloads.
- **The underlying math**: ray-sphere intersection, ray parameterization (`at(t) = origin + t*direction`), Lambertian diffuse scattering (`normal + random_unit_vector()`), specular reflection (`v - 2(v·n)n`), Snell's law refraction, antialiasing as Monte Carlo pixel sampling, and defocus-disk geometry for depth of field.

## Getting Started

```bash
git clone https://github.com/fitbogdan/rust_raytracer
cd rust_raytracer
cargo run --release > image.ppm
```

If you are on Windows, running with:
`cargo run --release | Out-File -Encoding ascii image.ppm `

Tends to work better because sometimes the formatting isn't ascii with the other command.



Render settings — image dimensions, samples per pixel, max ray bounce depth, camera position/orientation, FOV, and focus distance — are configured via the `Camera` struct in `main.rs`.

## Development Notes

Problem breakdowns and debugging notes from working through the book are tracked separately in a physical notebook and screenshots; a summary or link can be added here.

## Reference

Built by working through [*Ray Tracing in One Weekend*](https://raytracing.github.io/books/RayTracingInOneWeekend.html) by Peter Shirley.

## License

MIT
