mod cli;
mod errors;
mod operations;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Base64Encode { input } => {
            let output = operations::base64::encode(&input);
            println!("{}", output);
        }

        Commands::Base64Decode { input } => match operations::base64::decode(&input) {
            Ok(result) => println!("{}", result),
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::HexEncode { input } => {
            let output = operations::hex::encode(&input);
            println!("{}", output);
        }

        Commands::HexDecode { input } => match operations::hex::decode(&input) {
            Ok(result) => println!("{}", result),
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::UrlEncode { input } => {
            let output = operations::url::encode(&input);
            println!("{}", output);
        }

        Commands::UrlDecode { input } => match operations::url::decode(&input) {
            Ok(result) => println!("{}", result),
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::Sha256 { input } => {
            println!("{}", operations::hash::sha256(&input));
        }

        Commands::Md5 { input } => {
            println!("{}", operations::hash::md5(&input));
        }

        Commands::Rot13 { input } => {
            println!("{}", operations::rot13::transform(&input));
        }

        Commands::Xor { input, key } => {
            println!("{}", operations::xor::xor(&input, &key));
        }

        Commands::ExtractIp { file } => match operations::extract::extract_ips(&file) {
            Ok(ips) => {
                if ips.is_empty() {
                    println!("No IP addresses found.");
                } else {
                    for ip in ips {
                        println!("{}", ip);
                    }
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::ExtractUrl { file } => match operations::extract::extract_urls(&file) {
            Ok(urls) => {
                if urls.is_empty() {
                    println!("No URLs found.");
                } else {
                    for url in urls {
                        println!("{}", url);
                    }
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::ExtractEmail { file } => match operations::extract::extract_emails(&file) {
            Ok(emails) => {
                if emails.is_empty() {
                    println!("No email addresses found.");
                } else {
                    for email in emails {
                        println!("{}", email);
                    }
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::Stats { file } => match operations::stats::analyze(&file) {
            Ok(stats) => {
                println!("Characters : {}", stats.characters);
                println!("Words      : {}", stats.words);
                println!("Lines      : {}", stats.lines);
            }
            Err(e) => eprintln!("Error: {}", e),
        },

        Commands::Entropy { file } => match operations::entropy::calculate(&file) {
            Ok(entropy) => println!("Entropy: {:.4} bits/byte", entropy),
            Err(e) => eprintln!("Error: {}", e),
        },
    }
}
