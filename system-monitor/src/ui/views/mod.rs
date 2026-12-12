#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Dashboard,
    Cpu,
    Memory,
    Disk,
    Network,
    Processes,
    Settings,
}

impl View {
    pub fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Disk => "Disk",
            Self::Network => "Network",
            Self::Processes => "Processes",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "📊",
            Self::Cpu => "🖥️",
            Self::Memory => "🧠",
            Self::Disk => "💾",
            Self::Network => "🌐",
            Self::Processes => "📋",
            Self::Settings => "⚙️",
        }
    }
}

pub mod cpu;
pub mod dashboard;
pub mod disk;
pub mod memory;
pub mod network;
pub mod processes;
pub mod settings;
