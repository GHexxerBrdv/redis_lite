use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::commands::Commands;
use crate::storage::Storage;

pub async fn run_tcp_server(addr: &str, store: Storage) -> tokio::io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("Listening on {}", addr);

    loop {
        let (socket, _) = listener.accept().await?;
        let store = store.clone();

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, store).await {
                eprintln!("Error handling client: {}", e);
            }
        });
    }
}

async fn handle_client(stream: TcpStream, store: Storage) -> tokio::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut buf_reader = BufReader::new(reader);

    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = buf_reader.read_line(&mut line).await?;

        if bytes_read == 0 {
            break;
        }

        let cmd = Commands::parse(&line);
        let response = match cmd {
            Commands::Set(k, v) => {
                store.set(k, v);
                "+ok\r\n".to_string()
            }
            Commands::Get(k) => {
                if let Some(value) = store.get(k) {
                    format!("${}\r\n{}\r\n", value.len(), value)
                } else {
                    "-1\r\n".to_string()
                }
            }
            Commands::Del(k) => {
                let deleted = store.del(k);
                format!(":{}\r\n", if deleted { "1" } else { "0" })
            }
            Commands::Unknown => "-Err unknown command\r\n".to_string(),
        };

        writer.write_all(response.as_bytes()).await?;
    }
    Ok(())
}
