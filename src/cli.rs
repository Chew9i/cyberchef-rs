use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "cyberchef-rs",
    version,
    about = "A CyberChef-inspired command-line utility written in Rust"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Base64Encode {
        input: String,
    },

    Base64Decode {
        input: String,
    },

    HexEncode {
        input: String,
    },

    HexDecode {
        input: String,
    },

    UrlEncode {
        input: String,
    },

    UrlDecode {
        input: String,
    },

    Sha256 {
        input: String,
    },

    Md5 {
        input: String,
    },

    Rot13 {
        input: String,
    },

    Xor {
        input: String,

        #[arg(short, long)]
        key: String,
    },

    ExtractIp {
        file: String,
    },

    ExtractUrl {
        file: String,
    },

    ExtractEmail {
        file: String,
    },

    Stats {
        file: String,
    },

    Entropy {
        file: String,
    },
}
