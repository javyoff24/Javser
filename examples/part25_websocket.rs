use javser::backend::websocket::{WebSocketListener, WebSocketMessage};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = WebSocketListener::bind("127.0.0.1:3010")?;
    println!("Javser WebSocket server listening on ws://{}", listener.local_addr()?);

    listener.serve(|mut connection, peer| {
        println!("Client connected: {peer}");
        loop {
            match connection.read_message() {
                Ok(Some(WebSocketMessage::Text(message))) => {
                    if connection.send_text(&format!("Javser echo: {message}")).is_err() { break; }
                }
                Ok(Some(WebSocketMessage::Binary(bytes))) => {
                    if connection.send_binary(&bytes).is_err() { break; }
                }
                Ok(None) => break,
                Err(error) => {
                    eprintln!("WebSocket client {peer}: {error}");
                    let _ = connection.close();
                    break;
                }
            }
        }
        println!("Client disconnected: {peer}");
    })?;
    Ok(())
}
