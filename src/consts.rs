use std::f64::consts as f64consts;

// General Constants
pub const PI:              f64 = f64consts::PI; // PI
pub const C:               f64 = 299792458.0;   // Speed of Light
pub const RADS_PER_DEGREE: f64 = PI/180.0;      // Radians per degree
pub const DEGREES_PER_RAD: f64 = 180.0/PI;      // Degrees per radian

// Astronamical Constants:
pub const RE: f64 = 6378.135;          // Equatorial radius of the Earth [km] (WGS 72)
pub const KE: f64 = 7.43669161e-2;     // Square root of Earth's GM [earth_radii^(3/2) / min] (WGS 72)
pub const AE: f64 = 1.0;               // Distance units per Earth radius [dimensionless]
pub const F:  f64 = 1.0 / 298.26;      // Flattening of Earth [dimensionless] (WGS 72; WGS 84 is 1.0 / 298.257223563)
pub const J0: f64 = -1.0;              // Zeroth gravitational harmonic [dimensionless]
pub const J1: f64 = 0.0;               // First gravitational harmonic [dimensionless]
pub const J2: f64 = 1.0826158e-3;      // Second gravitational harmonic [dimensionless] (WGS 72)
pub const J3: f64 = -2.53881e-6;       // Third gravitational harmonic [dimensionless] (WGS 72)
pub const J4: f64 = -1.65597e-6;       // Fourth gravitational harmonic [dimensionless] (WGS 72)

// Lookups:
pub const IMAGE_EXTENSIONS: &[&str] = &[
  "jpg", "jpeg", "jfif", "pjpeg", "pjp", "jpe", "jif", // JPEG
  "png",                                               // PNG
  "gif",                                               // GIF
  "svg",                                               // SVG
  "webp",                                              // WebP
  "avif",                                              // AVIF
  "apng",                                              // APNG
  "ico", "cur",                                        // Icon
  "bmp", "dib",                                        // Bitmap
  "tif", "tiff",                                       // TIFF
  "heic", "heif",                                      // HEIF
  "jxl",                                               // JPEG XL
];

