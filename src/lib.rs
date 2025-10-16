use std::fmt;

mod actions {
    use super::Directions;

    const TOLERANCE: f32 = 0.001;

    pub fn vector_to_direction(vector: (i32, i32)) -> Directions {
        let (dx, dy) = vector;
        if dy > 0 {
            Directions::North
        } else if dy < 0 {
            Directions::South
        } else if dx < 0 {
            Directions::West
        } else if dx > 0 {
            Directions::East
        } else {
            assert_eq!((dx, dy), (0, 0));
            Directions::Stop
        }
    }

    pub fn reverse_direction(dir: Directions) -> Directions {
        match dir {
            Directions::North => Directions::South,
            Directions::South => Directions::North,
            Directions::East => Directions::West,
            Directions::West => Directions::East,
            Directions::Stop => Directions::Stop,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Directions {
    North,
    South,
    East,
    West,
    Stop,
}

pub trait Agent {
    fn new(index: i32) -> Self;
    fn get_action() -> Directions;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Configuration {
    pos: (i32, i32),
    direction: Directions,
}

impl Configuration {
    pub fn new(pos: (i32, i32), direction: Directions) -> Self {
        Self { pos, direction }
    }

    pub fn generate_successor(&self, vector: (i32, i32)) -> Self {
        let (x, y) = self.pos;
        let (dx, dy) = vector;
        let direction = if self.direction == Directions::Stop {
            Directions::Stop
        } else {
            actions::vector_to_direction(vector)
        };
        Configuration::new((x + dx, y + dy), direction)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum AgentType {
    Pacman,
    Ghost,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct AgentState {
    start: Configuration,
    configuration: Configuration,
    agent_type: AgentType,
    scared_timer: i32,
    num_carrying: i32,
    num_returned: i32,
}

impl AgentState {
    pub fn new(start_configuration: Configuration, is_pacman: bool) -> Self {
        Self {
            start: start_configuration,
            configuration: start_configuration,
            agent_type: if is_pacman {
                AgentType::Pacman
            } else {
                AgentType::Ghost
            },
            scared_timer: 0,
            num_carrying: 0,
            num_returned: 0,
        }
    }
}

impl fmt::Display for Directions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dir_str = match self {
            Directions::North => "North",
            Directions::South => "South",
            Directions::East => "East",
            Directions::West => "West",
            Directions::Stop => "Stop",
        };
        write!(f, "{}", dir_str)
    }
}

impl fmt::Debug for Directions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(x,y)=({}, {}), dir={}",
            self.pos.0, self.pos.1, self.direction
        )
    }
}

impl fmt::Display for AgentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            AgentType::Pacman => "Pacman",
            AgentType::Ghost => "Ghost",
        };
        write!(f, "{}", s)
    }
}

impl fmt::Display for AgentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.agent_type, self.configuration)
    }
}

macro_rules! impl_debug {
    ($t:ty) => {
        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(self, f)
            }
        }
    };
}

impl_debug!(Configuration);
impl_debug!(AgentType);
impl_debug!(AgentState);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_impl() {
        let config = Configuration::new((3, 4), Directions::North);
        assert_eq!(format!("{}", config), "(x,y)=(3, 4), dir=North");

        // Test that Display and Debug are equal for all types with impl_debug!
        assert_eq!(format!("{:?}", config), format!("{}", config));

        let dir = Directions::East;
        assert_eq!(format!("{:?}", dir), format!("{}", dir));

        let agent_type = AgentType::Pacman;
        assert_eq!(format!("{:?}", agent_type), format!("{}", agent_type));

        let agent_state = AgentState::new(config, true);
        assert_eq!(format!("{:?}", agent_state), format!("{}", agent_state));
    }

    #[test]
    fn test_generate_successor() {
        let config = Configuration::new((3, 4), Directions::North);
        let res = config
            .generate_successor((1, 0))
            .generate_successor((0, 1))
            .generate_successor((-1, 0))
            .generate_successor((0, -1));
        assert_eq!(config.pos, res.pos);
        assert_eq!(res.direction, Directions::South);
    }
}
