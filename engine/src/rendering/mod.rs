// Déclaration de sous-modules
pub mod color;
pub mod image;
pub mod framebuffer;
pub mod sprite;

// Réexportation pour simplifier l'import
pub use color::Color;
pub use image::Image;
pub use framebuffer::Framebuffer;
pub use sprite::Sprite;