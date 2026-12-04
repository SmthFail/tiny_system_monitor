mod utils;
mod devices;
use crate::devices::{cpu_info, gpu_info, network_info};

use tiny_tui::app::App;
use tiny_tui::children;
use tiny_tui::widgets::container_widget::{Container, Alignment, Layout};
use tiny_tui::widgets::box_widget::BoxWidget;



fn main() -> Result<(), tiny_tui::app_error::AppError> {
    let network_widget = BoxWidget::new()
            .border(true)
            .name(String::from("Network info"))
            .child(network_info::NetworkInfo::new()
    );
    let v_container = Container::new()
        .layout(Layout::Horizontal)
        .alignment(Alignment::Start)
        .children(
            children![
             BoxWidget::new()
                .border(true)
                .name(String::from("GPU"))
                .child(gpu_info::GpuInfo::new()),
            network_widget
            ]
        );
    let h_container = Container::new()
        .layout(Layout::Vertical)
        .alignment(Alignment::Start)
        .children(
            children![
                BoxWidget::new()
                    .border(true)
                    .name(String::from("CPU"))
                    .child(cpu_info::CpuInfo::new()),
                v_container
            ]
        );

    App::new(h_container).run()?;
    Ok(())
}
