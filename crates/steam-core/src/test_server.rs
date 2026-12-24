//! Faux serveur HTTP pour les tests.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
};

/// Répond à une seule requête. Renvoie l'adresse et, une fois la réponse envoyée, la requête.
pub fn serve(status: &'static str, body: &'static str) -> (String, JoinHandle<String>) {
    let (url, listener) = listen();
    let handle = thread::spawn(move || answer(listener.accept().unwrap().0, status, body));
    (url, handle)
}

/// Répond à plusieurs requêtes, dans l'ordre.
pub fn serve_all(answers: Vec<(&'static str, &str)>) -> (String, JoinHandle<Vec<String>>) {
    let (url, listener) = listen();
    let answers: Vec<_> = answers.into_iter().map(|(status, body)| (status, body.to_owned())).collect();
    let handle = thread::spawn(move || {
        answers
            .into_iter()
            .map(|(status, body)| answer(listener.accept().unwrap().0, status, &body))
            .collect()
    });
    (url, handle)
}

fn listen() -> (String, TcpListener) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    (format!("http://{}", listener.local_addr().unwrap()), listener)
}

fn answer(mut stream: TcpStream, status: &str, body: &str) -> String {
    let mut request = Vec::new();
    let mut buffer = [0; 1024];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        let read = stream.read(&mut buffer).unwrap();
        assert!(read > 0);
        request.extend_from_slice(&buffer[..read]);
    }
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    String::from_utf8(request).unwrap()
}
