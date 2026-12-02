// SPDX-License-Identifier: MPL-2.0

//! `sbx-ctl`: diagnostic and lighting control CLI skeleton.

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "sbx-ctl",
    version,
    about = "Creative Sound BlasterX USB HID control CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// List connected Sound BlasterX USB HID interfaces
    List,
    /// Query device firmware, active slot, and lighting state (not yet implemented)
    Info,
    /// Control device RGB lighting (not yet implemented)
    Led {
        #[command(subcommand)]
        action: LedAction,
    },
}

#[derive(Debug, Subcommand)]
enum LedAction {
    /// Turn master lighting on or off
    Power { state: String },
    /// Fill all LEDs with a hex RGB color (e.g. FF0000)
    Fill { hex: String },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::List => {
            let devices = sbx_hid::enumerate_devices()?;
            if devices.is_empty() {
                println!("No supported Sound BlasterX HID devices found.");
            } else {
                for dev in devices {
                    println!(
                        "{:?} (VID=0x{:04X}, PID=0x{:04X}, IF={}, UsagePage=0x{:04X}, Usage=0x{:04X}): {}",
                        dev.model,
                        sbx_proto::VID_CREATIVE,
                        dev.model.pid(),
                        dev.interface_number,
                        dev.usage_page,
                        dev.usage,
                        dev.path
                    );
                }
            }
        }
        Commands::Info | Commands::Led { .. } => {
            eprintln!("Not yet implemented.");
            std::process::exit(2);
        }
    }
    Ok(())
}
