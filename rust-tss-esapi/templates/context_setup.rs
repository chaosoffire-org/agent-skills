// Template: Context Setup with Different TCTI Options
// Purpose: Demonstrates various TCTI configurations for different use cases
// Usage: Copy and customize for your TPM access pattern
//
// Run: cargo run --example context_setup --features=abstraction
//
// TCTI = TPM Command Transmission Interface
// Determines how commands reach the TPM hardware

use tss_esapi::{Context, TctiNameConf, tcti_ldr::TabrmdConfig};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Option 1: Device TCTI (direct TPM access)
    // Single-user, not thread-safe
    // Linux: /dev/tpm0 or /dev/tpmrm0
    // Windows: TCTI not directly accessible, use TABRMD
    let context = Context::new(TctiNameConf::Device(Default::default()))?;
    println!("Device TCTI: Direct TPM access");

    // Option 2: TABRMD TCTI (resource manager daemon)
    // Multi-user, thread-safe, recommended for most use cases
    let context = Context::new_with_tabrmd(TabrmdConfig::default())?;
    println!("TABRMD TCTI: Resource manager daemon");

    // Option 3: TABRMD with custom socket address
    let custom_addr = SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
        2321,
    );
    let context = Context::new(TctiNameConf::Tabrmd(TabrmdConfig::Socket {
        address: custom_addr,
    }))?;
    println!("TABRMD TCTI: Custom socket address");

    // Option 4: From environment variable
    // Reads TCTI from TPM2TOOLS_TCTI or TCTI environment variable
    let context = Context::new(
        TctiNameConf::from_environment_variable()
            .expect("TCTI not found in environment")
    )?;
    println!("TCTI from environment");

    // TransientKeyContext with different TCTI
    use tss_esapi::abstraction::transient::TransientKeyContext;

    // Device TCTI for embedded/single-user scenarios
    let _ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Device(Default::default()))
        .build()?;

    // TABRMD for desktop/server applications
    let _ctx = TransientKeyContext::builder()
        .with_tcti(TctiNameConf::Tabrmd(Default::default()))
        .build()?;

    println!("All TCTI configurations work correctly");

    Ok(())
}
