use crate::resources::{
    BandwidthInfo, CpuInfo, GpuAllocation, GpuInfo, IpcConnection, IpcEndpoint, MemoryInfo,
    Platform, PlatformCaps, ProcessMemory, ServiceConfig, UserActivity,
};
use std::path::PathBuf;

#[derive(Default)]
pub struct WindowsPlatform;

impl WindowsPlatform {
    pub fn new() -> Self {
        Self
    }
}

fn unsupported(operation: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "{operation} : non disponible dans l'édition Windows CLI/gateway (daemon et Petals non inclus)"
    )
}

impl Platform for WindowsPlatform {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn capabilities(&self) -> PlatformCaps {
        PlatformCaps {
            cpu_affinity: false,
            cpu_priority: false,
            memory_limit: false,
            bandwidth_monitor: false,
            gpu_monitor: false,
            named_pipes: false,
            unix_sockets: false,
            cgroups_v2: false,
            launchd: false,
            windows_service: false,
        }
    }

    fn init(&mut self) -> anyhow::Result<()> {
        Ok(())
    }

    fn cpu_info(&self) -> anyhow::Result<CpuInfo> {
        Ok(CpuInfo {
            cores: std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            model: "Windows".to_string(),
            topology: crate::resources::CpuTopology::default(),
            per_core: vec![],
        })
    }

    fn set_cpu_affinity(&self, _cores: &[usize]) -> anyhow::Result<()> {
        Err(unsupported("set_cpu_affinity"))
    }

    fn set_cpu_priority(&self, _level: i32) -> anyhow::Result<()> {
        Err(unsupported("set_cpu_priority"))
    }

    fn memory_info(&self) -> anyhow::Result<MemoryInfo> {
        Err(unsupported("memory_info"))
    }

    fn process_memory(&self) -> anyhow::Result<ProcessMemory> {
        Err(unsupported("process_memory"))
    }

    fn bandwidth_info(&self) -> anyhow::Result<BandwidthInfo> {
        Ok(BandwidthInfo::default())
    }

    fn primary_interface(&self) -> anyhow::Result<String> {
        Err(unsupported("primary_interface"))
    }

    fn gpu_info(&self) -> anyhow::Result<Vec<GpuInfo>> {
        Ok(vec![])
    }

    fn suggest_gpu_allocation(&self, _ratio: f32) -> anyhow::Result<GpuAllocation> {
        Ok(GpuAllocation::default())
    }

    fn create_ipc_endpoint(&self, _name: &str) -> anyhow::Result<IpcEndpoint> {
        Err(unsupported("create_ipc_endpoint"))
    }

    fn connect_ipc(&self, _name: &str) -> anyhow::Result<Box<dyn IpcConnection>> {
        Err(unsupported("connect_ipc"))
    }

    fn uptime(&self) -> anyhow::Result<u64> {
        Err(unsupported("uptime"))
    }

    fn user_active(&self) -> anyhow::Result<UserActivity> {
        Ok(UserActivity::Unknown)
    }

    fn config_dir(&self) -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("polygone")
    }

    fn data_dir(&self) -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("polygone")
    }

    fn log_dir(&self) -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("polygone")
            .join("logs")
    }

    fn install_service(&self, _config: ServiceConfig) -> anyhow::Result<()> {
        Err(unsupported("install_service"))
    }

    fn uninstall_service(&self, _name: &str) -> anyhow::Result<()> {
        Err(unsupported("uninstall_service"))
    }

    fn start_service(&self, _name: &str) -> anyhow::Result<()> {
        Err(unsupported("start_service"))
    }

    fn stop_service(&self, _name: &str) -> anyhow::Result<()> {
        Err(unsupported("stop_service"))
    }
}
