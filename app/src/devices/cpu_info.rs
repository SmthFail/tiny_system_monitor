use std::cell::RefCell;
use std::rc::Rc;
use sysinfo::System;

use tiny_tui::{
    app_error::AppError,
    buffer::Buffer,
    children,
    widget::{ChildConstraints, Rect, Widget, WidgetBox},
    widgets::container_widget::{Container, Layout},
    widgets::progress_bar_widget::ProgressBar,
};

use std::time::Instant;

pub struct CpuInfo {
    sys: System,
    pub cpus_usage: Vec<Rc<RefCell<f64>>>,
    pub ram_used: Rc<RefCell<f64>>,
    pub ram_total: Rc<RefCell<f64>>,
    pub swap_used: Rc<RefCell<f64>>,
    pub swap_total: Rc<RefCell<f64>>,
    ui: Box<dyn Widget>,
}

impl CpuInfo {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();

        let cpu_count = sys.cpus().len();

        let cpus_usage = (0..cpu_count)
            .map(|_| Rc::new(RefCell::new(0.0)))
            .collect::<Vec<_>>();

        let ram_used = Rc::new(RefCell::new(0.0));
        let ram_total = Rc::new(RefCell::new(1.0));
        let swap_used = Rc::new(RefCell::new(0.0));
        let swap_total = Rc::new(RefCell::new(1.0));

        // create ui
        let ui = Container::new().layout(Layout::Vertical);

        // cpus container
        let cpus_container = Container::new().layout(Layout::Grid);

        let total_progress = Rc::new(RefCell::new(100.0));
        let mut cpus_container_vec: Vec<WidgetBox> = Vec::new();
        for (i, cpu_usage) in cpus_usage.iter().enumerate() {
            let cpu_progress =
                ProgressBar::new(&format!("{:3}", i), "%", cpu_usage, &total_progress, true);
            cpus_container_vec.push(cpu_progress.into());
        }

        // ram and swap
        let ram_progress = ProgressBar::new("RAM", "GB", &ram_used, &ram_total, false);
        let swap_progress = ProgressBar::new("SWP", "GB", &swap_used, &swap_total, false);

        let ui = ui.children(children![
            cpus_container.children(cpus_container_vec),
            ram_progress,
            swap_progress
        ]);
        CpuInfo {
            sys,
            cpus_usage,
            ram_used,
            ram_total,
            swap_used,
            swap_total,
            ui: Box::new(ui),
        }
    }

    fn update_data(&mut self) {
        self.sys.refresh_cpu_all();
        for (ind, cpu) in self.sys.cpus().iter().enumerate() {
            *self.cpus_usage[ind].borrow_mut() = cpu.cpu_usage() as f64;
        }

        self.sys.refresh_memory();
        // below convert all to Gb. TODO create autodetect
        *self.ram_used.borrow_mut() = self.sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        *self.ram_total.borrow_mut() = self.sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;

        *self.swap_used.borrow_mut() = self.sys.used_swap() as f64 / 1024.0 / 1024.0 / 1024.0;
        *self.swap_total.borrow_mut() = self.sys.total_swap() as f64 / 1024.0 / 1024.0 / 1024.0;
    }
}

impl Widget for CpuInfo {
    fn render(&mut self, buf: &mut Buffer, area: Rect) -> Result<(), AppError> {
        self.ui.render(buf, area)?;
        Ok(())
    }

    fn update(&mut self, now: Instant) -> Result<(), AppError> {
        self.update_data();
        self.ui.update(now)?;
        Ok(())
    }

    fn get_constraints(&self) -> ChildConstraints {
        self.ui.get_constraints()
    }
}
