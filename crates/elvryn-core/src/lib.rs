//! Le moteur de dessin d'Elvryn, indépendant de toute interface graphique.
//!
//! Un dessin est une liste de traits, chacun une suite de points du monde : il se redessine net
//! à tous les zooms et s'enregistre en quelques kilo-octets. Le moteur garde le modèle
//! ([`doc`]), son format de fichier ([`doc::format`]), l'historique ([`history`]), les gestes des
//! outils ([`editor`], [`tools`]), la caméra ([`camera`]) et l’export PNG, SVG et PDF ([`export`]).
//!
//! Il n'a aucune dépendance graphique ni système, pour pouvoir être compilé en WebAssembly.

pub mod camera;
pub mod doc;
pub mod editor;
pub mod export;
pub mod geometry;
pub mod history;
pub mod index;
pub mod num;
pub mod tools;
