use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use softdrop::qr;
use softdrop::{RunningServer, ServerConfig};

struct CliArgs {
    port: u16,
    dir: PathBuf,
    name: String,
    host: Option<String>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut port: u16 = 5331;
    let mut dir = PathBuf::from("./softdrop-files");
    let mut name = default_host_name();
    let mut host: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" | "--port" => {
                let val = args.next().ok_or("Missing value for --port")?;
                port = val.parse().map_err(|_| format!("Invalid port: {val}"))?;
            }
            "-d" | "--dir" => {
                let val = args.next().ok_or("Missing value for --dir")?;
                dir = PathBuf::from(val);
            }
            "-n" | "--name" => {
                let val = args.next().ok_or("Missing value for --name")?;
                name = val;
            }
            "--host" => {
                let val = args.next().ok_or("Missing value for --host")?;
                host = Some(val);
            }
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            other => return Err(format!("Unknown option: {other}")),
        }
    }

    Ok(CliArgs {
        port,
        dir,
        name,
        host,
    })
}

fn print_help() {
    println!(
        "SoftDrop - Local Wi-Fi file transfer and shared clipboard\n\n\
         Usage:\n  softdrop [options]\n\n\
         Options:\n  \
           -p, --port <PORT>   Port to listen on (default: 5331)\n  \
           -d, --dir <PATH>    Folder for received files (default: ./softdrop-files)\n  \
           -n, --name <NAME>   Display name for this host\n  \
               --host <IP>     Override advertised LAN IP address\n  \
           -h, --help          Show this help message"
    );
}

fn default_host_name() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "My Computer".to_string())
}

#[tokio::main]
async fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("Error: {msg}\nRun `softdrop --help` for usage.");
            std::process::exit(2);
        }
    };

    let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), args.port);
    let config = ServerConfig {
        bind_addr,
        storage_dir: args.dir.clone(),
        host_name: args.name,
        advertised_host: args.host,
    };

    let server = match RunningServer::bind(config).await {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Could not start SoftDrop on port {}: {err}", args.port);
            std::process::exit(1);
        }
    };

    let interfaces = server.state.network_interfaces();
    let default_url = interfaces
        .first()
        .map(|i| i.url.clone())
        .unwrap_or_else(|| server.lan_url.clone());
    let pair_url = server.state.pair_url_for(&default_url).await;
    let creds = server.state.pair_credentials().await;
    let formatted_pin = format!("{} {}", &creds.pin[..3], &creds.pin[3..]);

    println!();
    println!("SoftDrop is running");
    println!("  Host UI : http://127.0.0.1:{}", server.local_addr.port());
    println!("  Pair PIN: {formatted_pin}");
    println!("  Storage : {}", args.dir.display());
    println!("  Networks:");
    for (idx, iface) in interfaces.iter().enumerate() {
        let marker = if idx == 0 { "*" } else { " " };
        println!("   {marker} {:<8} ({}) -> {}", iface.label, iface.name, iface.url);
    }
    println!();
    println!("Scan this QR code from Android or another device on the same network:");
    println!();
    if let Ok(art) = qr::render_terminal(&pair_url) {
        println!("{art}");
    }
    println!("Pair link: {pair_url}");
    println!("Press Ctrl+C to stop.");

    if let Err(err) = server.serve_until_shutdown().await {
        eprintln!("Server error: {err}");
        std::process::exit(1);
    }
}
