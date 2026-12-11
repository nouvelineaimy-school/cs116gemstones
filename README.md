# CS116A Final Project: Modeling and Rendering Cut Stones with Refraction
A Whitted-style ray tracer that renders a sapphire, pink diamond, emerald, and garnet as flat-faced meshes. Uses refraction, Fresnel reflection, total internal reflection, Beer-Lambert absorption, and dispersion on a dark studio floor.
## Build and run instructions
In the project's folder, open the Terminal and do
```
cargo run --release
```
to render the gemstones, and
```
cargo test
```
to run tests. Known to run with Rust version 1.98.0 and uses glam, image, and rayon crates. 
## Images
| Image | File | How to reproduce |
|---|---|---|
| Hero | `gems.png` | `cargo run --release` |
| Before (base renderer) / after with same camera | `before.png` / `gems.png` | `cargo run --release -- before` |
| Bug (shadow acne) / fix with same camera | `bug_shadow_acne.png` / `gems.png` | `cargo run --release -- bug` |

## Lectures
### Lecture 10 - Refraction
- Refraction, Fresnel, TIR, dispersion, and recursive color in render.rs
### Lecture 11-12 - Meshes & Rendering Meshes
- Gemstone meshes in gem.rs
### Lecture 15 - Accelerating Ray Tracing
- Slab test and bounding box in polymesh.rs
### Lecture 17 - Image-Based Lighting
- Environment and tone mapping in render.rs

## Video
[demo link](https://drive.google.com/file/d/10RG02oPdRU4bumc3RMpbDW9Eza5PlMmj/view?usp=sharing)

## References
- T. Whitted, "An improved illumination model for shaded display", Communications of the ACM 23(6), 1980. https://www.cs.drexel.edu/~deb39/Classes/Papers/p343-whitted.pdf (Used for: the recursive ray tracing structure in color().)
- C. Schlick, "An inexpensive BRDF model for physically-based rendering", Computer Graphics Forum 13(3), 1994. https://wiki.jmonkeyengine.org/docs/3.8/tutorials/_attachments/Schlick94.pdf (Used for: the Fresnel reflectance approximation in schlick().)
- S. Guy and C. Soler, "Graphics gems revisited: fast and physically-based rendering of gemstones", ACM Transactions on Graphics 23(3), 2004. https://hal.inria.fr/inria-00510165 (Used for: Indices of refraction and physics of lights inside gemstones.)
- Y. Sun et al., "Rendering diamonds", Proceedings of the Western Computer Graphics Symposium, 2000. https://www.cs.sfu.ca/~mark/ftp/Skigraph00/renderDiamonds.pdf (Used for: absorption and dispersion in a ray-traced diamond.)

Other resources (not academic references):

- StoneAlgo, "The Emerald Cut Diamond Guide" (blog). https://www.stonealgo.com/blog/the-emerald-cut-diamond-guide/ (Used for: Emerald cut proportions)
- GIA, "Diamond Anatomy Explained" (web article). https://4cs.gia.edu/en-us/blog/diamond-anatomy-explained/ (Used for: Brilliant cut proportions)
