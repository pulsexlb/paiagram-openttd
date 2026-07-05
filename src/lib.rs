use anyhow::Result;
use bevy_moder_api::*;
use openttd_train_order::{client::ScheduleClient, transport::WasiTransport};
use paiagram_sdk::{station::*, ui::*};

mod_def!("openttd");

#[system(schedule = Startup)]
fn init_ui() {
    let tab = ModTab::new("openttd", "OpenTTD");
    let tab_id = tab.tab_id.clone();
    spawn!(tab);
    spawn!(Container {
        node_id: "root".into(),
        tab_id: tab_id.clone(),
        parent_node_id: None,
        layout: ContainerLayout::Column
    });
    spawn!(Label {
        node_id: "ip_input_label".into(),
        tab_id: tab_id.clone(),
        parent_node_id: Some("root".into()),
        text: "address:".into()
    });
    spawn!(TextEdit {
        node_id: "ip_input".into(),
        tab_id: tab_id.clone(),
        parent_node_id: Some("root".into()),
        text: "".into(),
        hint: "Enter IP address".into()
    });
    spawn!(Button {
        node_id: "connect".into(),
        tab_id: tab_id.clone(),
        parent_node_id: Some("root".into()),
        text: "Connect".into(),
        clicked: false
    });
}

#[system(schedule = Update)]
fn update() {
    for (button,) in query_mut!(Button).iter_mut() {
        if button.clicked {
            if button.node_id == "connect" {
                if let Some(ip_input) = query!(TextEdit)
                    .into_iter()
                    .find(|(t,)| t.node_id == "ip_input")
                {
                    log_info!("Connecting to OpenTTD server at: {}", ip_input.0.text);
                    connect_to_openttd(&ip_input.0.text)
                        .unwrap_or_else(|e| {
                            log_error!("Failed to connect to OpenTTD server: {}", e);
                        });
                }
            }
            button.clicked = false;
        }
    }
}

fn connect_to_openttd(ip: &str) -> Result<()> {
    let transport = WasiTransport::connect(ip)?;
    let mut client = ScheduleClient::new(Box::new(transport), "");

    match client.auth() {
        Ok(true) => log_info!("Authenticated OK"),
        Ok(false) => {
            log_error!("Auth rejected");
            return Ok(());
        }
        Err(e) => log_error!("Auth note (no token set): {e}"),
    }
    client.ping()?;
    let stations = client.list_stations()?;
    for s in &stations {
        trigger_event!(
            CreateNewStation,
            CreateNewStation {
                name: Some(s.name.clone().into()),
                coor: NodeCoor {
                    lon: s.x as f64 / 100.,
                    lat: s.y as f64 / 100.,
                },
            }
        );
    }
    log_info!("Connected to OpenTTD server at: {}", ip);
    Ok(())
}
