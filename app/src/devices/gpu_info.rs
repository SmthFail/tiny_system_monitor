use nvml_wrapper::enum_wrappers::device::TemperatureSensor;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use nvml_wrapper::enum_wrappers::device::PcieUtilCounter;
use nvml_wrapper::{Nvml, error::NvmlError};
use tiny_tui::{
    app_error::AppError,
    buffer::Buffer,
    cell_types::CellString,
    children,
    widget::WidgetBox,
    widget::{ChildConstraints, Rect, Widget},
    widgets::container_widget::{Container, Layout},
    widgets::error_widget::ErrorWidget,
    widgets::progress_bar_widget::ProgressBar,
    widgets::text_widget::TextWidget,
};

use std::ffi::OsStr;

struct Gpu {
    index: u32,
    gpu_info: String,
    memory_used: Rc<RefCell<f64>>,
    memory_total: Rc<RefCell<f64>>,
    utilization_rate: Rc<RefCell<f64>>,
    temperature: f64,
    param_string: CellString,
}

impl Gpu {
    fn new(index: u32, nvml: &Nvml) -> Result<Self, AppError> {
        let device = match nvml.device_by_index(index) {
            Ok(device) => device,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot access GPU {}: {}",
                    index, err
                )));
            }
        };

        let name = match device.name() {
            Ok(name) => name,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot read GPU device name: {:?}",
                    err
                )));
            }
        };

        let capability = match device.cuda_compute_capability() {
            Ok(compute_capability) => {
                format!("{}.{}", compute_capability.major, compute_capability.minor)
            }
            Err(_err) => "".to_string(),
        };

        let gpu_info = format!("{}, Cap: {}", name, capability);

        let temperature = match device.temperature(TemperatureSensor::Gpu) {
            Ok(temperature) => temperature as f64,
            Err(err) => return Err(AppError::error(format!("Cannot read temperature: {}", err))),
        };

        let memory_info = match device.memory_info() {
            Ok(memory_info) => memory_info,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot get memory info: {:?}",
                    err
                )));
            }
        };

        let tx = match device.pcie_throughput(PcieUtilCounter::Send) {
            Ok(tx) => tx,
            Err(err) => return Err(AppError::error(format!("Cannot get PCIE TX: {:?}", err))),
        };

        let rx = match device.pcie_throughput(PcieUtilCounter::Receive) {
            Ok(rx) => rx,
            Err(err) => return Err(AppError::error(format!("Cannot get PCIE RX: {:?}", err))),
        };

        let mut param_string = CellString::new();
        param_string.update(format!(
            "T:{}℃ , Rx: {} KB/s, Tx: {}KB/s",
            temperature, rx, tx
        ));

        let utilization_rate = match device.utilization_rates() {
            Ok(utilization_rates) => Rc::new(RefCell::new(utilization_rates.gpu as f64)),
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot get utilization rates: {:?}",
                    err
                )));
            }
        };

        let memory_used = memory_info.used as f64 / 1024.0 / 1024.0 / 1024.0;
        let memory_total = memory_info.total as f64 / 1024.0 / 1024.0 / 1024.0;

        Ok(Gpu {
            index,
            gpu_info,
            temperature,
            memory_used: Rc::new(RefCell::new(memory_used)),
            memory_total: Rc::new(RefCell::new(memory_total)),
            utilization_rate,
            param_string,
        })
    }

    fn update(&mut self, nvml: &Nvml) -> Result<(), AppError> {
        let device = match nvml.device_by_index(self.index) {
            Ok(device) => device,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot access GPU {}: {}",
                    self.index, err
                )));
            }
        };

        *self.memory_used.borrow_mut() = match device.memory_info() {
            Ok(memory_info) => memory_info.used as f64 / 1024.0 / 1024.0 / 1024.0,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot get memory info: {:?}",
                    err
                )));
            }
        };

        *self.utilization_rate.borrow_mut() = match device.utilization_rates() {
            Ok(utilization_rates) => utilization_rates.gpu as f64,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Cannot get utilization rates: {:?}",
                    err
                )));
            }
        };

        self.temperature = match device.temperature(TemperatureSensor::Gpu) {
            Ok(temperature) => temperature as f64,
            Err(err) => return Err(AppError::error(format!("Cannot read temperature: {}", err))),
        };

        let rx = match device.pcie_throughput(PcieUtilCounter::Receive) {
            Ok(rx) => rx as f64,
            Err(err) => return Err(AppError::error(format!("Cannot get PCIE RX: {:?}", err))),
        };

        let tx = match device.pcie_throughput(PcieUtilCounter::Send) {
            Ok(tx) => tx as f64,
            Err(err) => return Err(AppError::error(format!("Cannot get PCIE TX: {:?}", err))),
        };

        self.param_string.update(format!(
            "T:{}℃ , Rx: {} KB/s, Tx: {}KB/s",
            self.temperature, rx, tx
        ));
        Ok(())
    }
}

pub struct GpuInfo {
    nvml: Option<Nvml>,
    gpus: Vec<Gpu>,
    ui: Box<dyn Widget>,
    initialization_error: Option<AppError>,
}

impl GpuInfo {
    pub fn new() -> Self {
        // Try to initialize but gracefully handle errors
        match Self::_try_new() {
            Ok(gpu_info) => gpu_info,
            Err(error) => {
                // Create a fallback state when initialization fails
                GpuInfo {
                    nvml: None,
                    gpus: Vec::new(),
                    ui: Box::new(Container::new()),
                    initialization_error: Some(error),
                }
            }
        }
    }

    fn _try_new() -> Result<Self, AppError> {
        let nvml = match Self::_search_nvml() {
            Ok(nvml) => nvml,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Error in load gpu driver: {}",
                    err
                )));
            }
        };

        let device_count = match nvml.device_count() {
            Ok(count) => count,
            Err(err) => {
                return Err(AppError::error(format!(
                    "Error getting device count: {}",
                    err
                )));
            }
        };

        let mut gpus = Vec::new();
        for i in 0..device_count {
            let gpu = match Gpu::new(i, &nvml) {
                Ok(g) => g,
                Err(err) => {
                    return Err(AppError::error(format!(
                        "Error creating GPU {}: {}",
                        i, err.message
                    )));
                }
            };
            gpus.push(gpu)
        }

        // create ui
        let ui = Container::new().layout(Layout::Vertical);

        let mut gpus_container: Vec<WidgetBox> = Vec::new();

        for gpu in gpus.iter() {
            // set height to 5(with 1 space) untill implement auto size of container
            let info_string = &gpu.gpu_info.to_string();
            let total_gpu = Rc::new(RefCell::new(100.0));
            let gpu_container = Container::new()
                .layout(Layout::Vertical)
                .max_height(5)
                .children(children![
                    TextWidget::new_static(info_string),
                    TextWidget::new_editable(gpu.param_string.clone()),
                    ProgressBar::new("GPU", "GB", &gpu.memory_used, &gpu.memory_total, false),
                    ProgressBar::new("RAM", "%", &gpu.utilization_rate, &total_gpu, true),
                ]);

            gpus_container.push(gpu_container.into());
        }

        let ui = ui.children(gpus_container);

        Ok(GpuInfo {
            nvml: Some(nvml),
            gpus,
            ui: Box::new(ui),
            initialization_error: None,
        })
    }

    fn _search_nvml() -> Result<Nvml, NvmlError> {
        if let Ok(nvml) = Nvml::init() {
            return Ok(nvml);
        }

        let candidates: &[&str] = &["libnvidia-ml.so", "libnvidia-ml.so.1"];

        for &name in candidates {
            let lib_path = OsStr::new(name);
            match Nvml::builder().lib_path(lib_path).init() {
                Ok(nvml) => return Ok(nvml),
                Err(NvmlError::LibloadingError(_)) => continue,
                Err(e) => return Err(e),
            }
        }
        Err(NvmlError::LibraryNotFound)
    }

    pub fn update(&mut self, now: Instant) -> Result<(), AppError> {
        if let Some(ref error) = self.initialization_error {
            return Err(error.clone());
        }

        if let Some(ref nvml) = self.nvml {
            for gpu in self.gpus.iter_mut() {
                gpu.update(nvml)?;
            }
            // Update the UI
            self.ui.update(now)?;
        } else {
            // If there's no NVML (due to initialization error), just update the UI container
            self.ui.update(now)?;
        }

        Ok(())
    }
}

impl Widget for GpuInfo {
    fn render(&mut self, buf: &mut Buffer, area: Rect) -> Result<(), AppError> {
        if let Some(ref error) = self.initialization_error {
            // If there was an initialization error, show an error widget instead
            let mut error_widget = ErrorWidget::new(error);
            return error_widget.render(buf, area);
        }

        self.ui.render(buf, area)
    }

    fn update(&mut self, now: Instant) -> Result<(), AppError> {
        // Call the struct's update method which handles the error state
        self.update(now)
    }

    fn get_constraints(&self) -> ChildConstraints {
        // Always return flexible constraints, the error widget will handle sizing internally
        ChildConstraints {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
        }
    }
}
