use crate::config::AMBIENT_TEMP;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum El {
    Empty, Sand, Water, Lava, Fire, Stone, Wood,
    Steam, Smoke, Oil, Acid, Ice, Glass, Metal,
}

impl El {
    /// Heavier elements displace lighter ones. 255 = immovable.
    #[inline]
    pub fn density(self) -> u8 {
        match self {
            El::Empty => 0,
            El::Fire | El::Smoke | El::Steam => 1,
            El::Oil => 8,    // floats on water
            El::Water => 10,
            El::Acid => 11,  // sinks under water
            El::Lava => 12,
            El::Sand => 20,
            El::Stone | El::Wood | El::Ice | El::Glass | El::Metal => 255,
        }
    }

    pub fn is_solid(self) -> bool {
        matches!(self, El::Stone | El::Metal | El::Wood | El::Glass | El::Ice)
    }

    pub fn is_liquid(self) -> bool {
        matches!(self, El::Water | El::Oil | El::Acid | El::Lava)
    }

    /// Temperature (°C) a newly placed cell starts at. Used from Step 10.
    pub fn initial_temp(self) -> f32 {
        match self {
            El::Fire => 700.0,
            El::Lava => 1100.0,
            El::Ice => -20.0,
            _ => AMBIENT_TEMP,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            El::Empty => "Eraser", El::Sand => "Sand", El::Water => "Water",
            El::Lava => "Lava", El::Fire => "Fire", El::Stone => "Stone",
            El::Wood => "Wood", El::Steam => "Steam", El::Smoke => "Smoke",
            El::Oil => "Oil", El::Acid => "Acid", El::Ice => "Ice",
            El::Glass => "Glass", El::Metal => "Metal",
        }
    }
}