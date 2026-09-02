mod components;
mod network;
mod test;
mod client_plugin;
mod server_plugin;

use bevy::prelude::*;
use std::io;
use clap::{Parser};
use crate::client_plugin::ClientPlugin;
use crate::server_plugin::ServerPlugin;

#[derive(Parser, Debug)]
enum Args {
    Client {
        #[arg(short, long)]
        remote_address: Option<String>,
    },
    Server
}

fn main() -> io::Result<()> {
    let mut app = App::new();

    match Args::parse() {
        Args::Client { remote_address } => app.add_plugins(ClientPlugin { remote_address }),
        Args::Server => app.add_plugins(ServerPlugin)
    };

    app.run();

    Ok(())
}
