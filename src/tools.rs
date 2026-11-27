//! Outils et leurs raccourcis.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Brush,
    Rect,
    Ellipse,
    Line,
    Eraser,
    Select,
    Hand,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Brush,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Line,
        Tool::Eraser,
        Tool::Select,
        Tool::Hand,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Brush => "Pinceau",
            Tool::Rect => "Rectangle",
            Tool::Ellipse => "Cercle",
            Tool::Line => "Ligne",
            Tool::Eraser => "Gomme",
            Tool::Select => "Sélection",
            Tool::Hand => "Déplacer la vue",
        }
    }

    /// La lettre qui choisit l'outil.
    pub fn key(self) -> char {
        match self {
            Tool::Brush => 'B',
            Tool::Rect => 'R',
            Tool::Ellipse => 'C',
            Tool::Line => 'L',
            Tool::Eraser => 'E',
            Tool::Select => 'S',
            Tool::Hand => 'H',
        }
    }
}
