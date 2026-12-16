//! The viewer of the Gallery and what belongs to it, for other apps of the phone as well:
//!
//! - make a `Shelf` once: pictures on their way to the screen, favorites, albums, deleting with undo, the message at
//!   the bottom and the choice of an album
//! - `Viewer::open` shows photos, growing out of a rectangle; drop it when `closed()` says so
//! - every frame: `shelf.begin()`, your own drawing, `viewer.draw(..)`, `shelf.draw(..)`; go on while one returns true
//! - every touch: `shelf.touch(..)`, and if that returns false `viewer.touch(..)`
//! - Edit opens the editor over the viewer; edits live in `edits` beside the albums file
//! - to turn with the phone: `held::in_sight(true)` while the window can be seen, and `held::turned()` for the window
//! - at the end: `shelf.finish()`, or deleted photos come back
mod bus;
pub mod days;
mod editor;
pub mod look;
pub mod pictures;
mod sheet;
pub mod shelf;
mod video;
pub mod viewer;
pub use ui::held;
