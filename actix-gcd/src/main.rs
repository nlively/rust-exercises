use actix_web::{
    get, post, web,
    App, Responder, HttpServer, HttpResponse, 
    http::{
        Method, StatusCode,
        header::{ContentType},
    },
};
use serde::Deserialize;

// computes greatest common divisor of two integers, using euclid's algorithm
fn gcd(mut n: u64, mut m: u64) -> u64 {
    assert!(n != 0 && m != 0);
    while m != 0 {
        if m < n {
            let t = m;
            m = n;
            n = t;
        }
        m = m % n;
    }
    n
}

#[derive(Deserialize)]
struct GcdParameters {
    n: u64,
    m: u64,
}

#[get("/")]
async fn get_index() -> impl Responder {
    let response = format!(
        r#"
            <title>GCD Calculator</title>
            <form action="/gcd" method="post">
            <input type="text" name="n" />
            <input type="text" name="m" />
            <button type="submit">Compute GCD</button>
            </form>
        "#
    );

    HttpResponse::build(StatusCode::OK)
        .content_type(ContentType::html())
        .body(response)
} 

#[post("/gcd")]
async fn post_gcd(form: web::Form<GcdParameters>) -> impl Responder {
    if form.n == 0 || form.m == 0 {
        return HttpResponse::build(StatusCode::BAD_REQUEST)
            .content_type(ContentType::html())
            .body("Computing the GCD with zero is boring.");
    }

    let response = format!("The greatest common divisor of the numbers {} and {} is <b>{}</b>",
        form.n, form.m, gcd(form.n, form.m));

    HttpResponse::build(StatusCode::OK)
        .content_type(ContentType::html())
        .body(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let server = HttpServer::new(|| {
        App::new()
        .service(get_index)
        .service(post_gcd)
    });

    let host = "127.0.0.1";
    let port = 3002;

    println!("Serving on {}:{}...", host, port);
    server
        .bind((host, port)).expect("error binding server to address")
        .run()
        .await
}

