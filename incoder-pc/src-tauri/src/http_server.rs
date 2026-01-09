use actix_web::{post, get, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use super::{HTTP_PORT};
use crate::db;
use crate::db::InsertResult;
use crate::types;

// 重新导出类型，使其在外部模块中可见
pub use types::{DataRequest, DataResponse, HttpEvent};

// 事件通道类型别名
pub type EventSender = mpsc::Sender<HttpEvent>;

// Echo请求数据结构
#[derive(Serialize, Deserialize)]
struct EchoRequest {
    message: String,
}

// 根路径处理器
#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok().body("Incoder HTTP Server is running!")
}

// Echo端点处理器
#[post("/echo")]
async fn echo(data: web::Json<EchoRequest>) -> impl Responder {
    HttpResponse::Ok().json(web::Json(EchoRequest { message: data.message.clone() }))
}

// 数据处理端点
#[post("/data")]
async fn handle_data(
    data: web::Json<DataRequest>,
    event_sender: web::Data<EventSender>
) -> impl Responder {
    let request = data.into_inner();

    // 存储数据到SQLite数据库（带查重）
    match db::insert_code_data(&request.name, &request.code, &request.data) {
        InsertResult::Success => {
            println!("Data stored in database successfully");

            // 通过事件通道发送新数据事件
            let event = HttpEvent {
                event_type: "add-new-data".to_string(),
                data: request.clone()
            };

            if let Err(e) = event_sender.send(event) {
                eprintln!("Failed to send event: {}", e);
            }

            let response = DataResponse {
                status: "success".to_string(),
                message: "Data received and processed successfully".to_string(),
                received: request
            };
            HttpResponse::Ok().json(response)
        }
        InsertResult::Duplicate => {
            println!("Duplicate data rejected: name={}, code={}", request.name, request.code);
            let response = DataResponse {
                status: "duplicate".to_string(),
                message: "数据重复，该记录已存在".to_string(),
                received: request
            };
            HttpResponse::Conflict().json(response)
        }
        InsertResult::Error(err_msg) => {
            eprintln!("Failed to store data in database: {}", err_msg);
            let response = DataResponse {
                status: "error".to_string(),
                message: format!("数据存储失败: {}", err_msg),
                received: request
            };
            HttpResponse::InternalServerError().json(response)
        }
    }
}

// 运行HTTP服务器
pub async fn run_server(event_sender: EventSender) -> std::io::Result<()> {
    // 尝试从8080到8800的端口
    let port_range = 8080..=8800;
    
    for port in port_range {
        let event_sender_clone = event_sender.clone();
        match HttpServer::new(move || {
            App::new()
                .app_data(web::Data::new(event_sender_clone.clone()))
                .service(index)
                .service(echo)
                .service(handle_data)
        })
        .bind(("0.0.0.0", port)) {
            Ok(server) => {
                // 更新全局端口变量
                HTTP_PORT.store(port as u32, Ordering::SeqCst);
                println!("HTTP Server running on port {}", port);
                return server.run().await;
            },
            Err(_) => {
                println!("Port {} is busy, trying next...", port);
                continue;
            },
        }
    }
    
    Err(std::io::Error::new(
        std::io::ErrorKind::AddrInUse,
        "No available ports found in range 8080-8800",
    ))
}