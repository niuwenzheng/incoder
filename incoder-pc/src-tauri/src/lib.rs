// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod db;
mod http_server;
mod types;
use db::InsertResult;
use http_server::EventSender;
use calamine::{open_workbook, Xlsx, Reader, DataType};
use std::path::Path;
use rust_xlsxwriter::Workbook;
use tauri::Emitter;

// 定义全局HTTP端口变量，使用原子类型确保线程安全
use std::sync::atomic::AtomicU32;
pub static HTTP_PORT: AtomicU32 = AtomicU32::new(8080); // 默认端口

// 定义全局Excel文件路径变量，使用Mutex确保线程安全
use std::string::String;

// 导入跨线程通讯模块
use std::sync::mpsc;

// 辅助函数：将Excel单元格数据转换为字符串
fn cell_to_string(cell: &DataType) -> String {
    match cell {
        DataType::Empty => "".to_string(),
        DataType::String(s) => s.clone(),
        DataType::Float(f) => f.to_string(),
        DataType::Int(i) => i.to_string(),
        DataType::Bool(b) => b.to_string(),
        DataType::Error(e) => format!("Error: {:?}", e),
        DataType::DateTime(dt) => dt.to_string(),
        DataType::DateTimeIso(dt) => dt.clone(),
        DataType::DurationIso(dt) => dt.clone(),
        _ => cell.to_string(),
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn set_file_path(path: &str) -> String {

    // 获取Excel文件路径
    let excel_path = Path::new(path);

    // 检查文件是否存在
    if !excel_path.exists() {
        return "Excel file not found".to_string();
    }

    // 读取现有Excel文件
    let mut workbook: Xlsx<_> = open_workbook(excel_path).unwrap();

    // 获取第一个sheet
    let worksheet = match workbook.worksheet_range_at(0) {
        Some(Ok(range)) => range.clone(),
        _ => return "Failed to read worksheet".to_string(),
    };

    // 读取数据添加到sqlite数据库的code_data表
    for row in worksheet.rows() {
        let name = row.get(0).map(|cell| cell_to_string(cell));
        let code = row.get(1).map(|cell| cell_to_string(cell));
        let data = row.get(2).map(|cell| cell_to_string(cell));
        if let (Some(name), Some(code), Some(data)) = (name, code, data) {
            // 存储数据到SQLite数据库（跳过重复数据）
            match db::insert_code_data(&name, &code, &data) {
                InsertResult::Success => println!("Data stored in database successfully"),
                InsertResult::Duplicate => println!("Skipped duplicate data: name={}, code={}", name, code),
                InsertResult::Error(e) => eprintln!("Failed to store data in database: {}", e),
            };
        }
    }

    format!("File path set to: {}", path)
}

#[tauri::command]
fn get_local_ip() -> String {
    // 使用标准库创建临时UDP socket来获取本地IP地址
    let socket = match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(_) => return "Failed to create socket".to_string(),
    };

    // 连接到一个公共地址以确定本地IP
    if let Err(_) = socket.connect("8.8.8.8:80") {
        return "Failed to connect".to_string();
    }

    // 获取本地地址
    let local_addr = match socket.local_addr() {
        Ok(addr) => addr,
        Err(_) => return "Failed to get local address".to_string(),
    };

    // 获取IPv4地址部分
    if let std::net::IpAddr::V4(ipv4) = local_addr.ip() {
        ipv4.to_string()
    } else {
        "Failed to get IPv4 address".to_string()
    }
}

#[tauri::command]
fn get_http_port() -> String {
    // 返回当前HTTP服务器端口
    HTTP_PORT
        .load(std::sync::atomic::Ordering::SeqCst)
        .to_string()
}

// 数据库相关Tauri命令
#[tauri::command]
fn insert_code_data(name: String, code: String, data: String) -> Result<(), String> {
    match db::insert_code_data(&name, &code, &data) {
        InsertResult::Success => Ok(()),
        InsertResult::Duplicate => Err("数据重复，该记录已存在".to_string()),
        InsertResult::Error(e) => Err(format!("Failed to insert data: {}", e)),
    }
}

#[tauri::command]
fn get_code_data(
    name: String,
    code: String,
) -> Result<Option<(String, String, String, i64, i64)>, String> {
    match db::get_code_data_by_name_and_code(&name, &code) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Failed to get data: {}", e)),
    }
}

#[tauri::command]
fn get_all_code_data() -> Result<Vec<(String, String, String, i64, i64)>, String> {
    match db::get_all_code_data() {
        Ok(results) => Ok(results),
        Err(e) => Err(format!("Failed to get all data: {}", e)),
    }
}

#[tauri::command]
fn delete_code_data(name: String, code: String) -> Result<bool, String> {
    match db::delete_code_data_by_name_and_code(&name, &code) {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Failed to delete data: {}", e)),
    }
}

#[tauri::command]
fn clear_all_data() -> Result<(), String> {
    match db::clear_all_data() {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to clear all data: {}", e)),
    }
}

#[tauri::command]
fn export_to_excel(output_path: String) -> Result<(), String> {
    // 获取所有数据
    let data = match db::get_all_code_data() {
        Ok(results) => results,
        Err(e) => return Err(format!("Failed to get data: {}", e)),
    };

    // 创建工作簿
    let mut workbook = Workbook::new();

    // 添加工作表
    let worksheet = workbook.add_worksheet().set_name("数据表")
        .map_err(|e| format!("Failed to create worksheet: {:?}", e))?;

    // 写入表头
    worksheet.write(0, 0, "名称")
        .map_err(|e| format!("Failed to write header: {:?}", e))?;
    worksheet.write(0, 1, "代码")
        .map_err(|e| format!("Failed to write header: {:?}", e))?;
    worksheet.write(0, 2, "数据")
        .map_err(|e| format!("Failed to write header: {:?}", e))?;
    worksheet.write(0, 3, "创建时间")
        .map_err(|e| format!("Failed to write header: {:?}", e))?;
    worksheet.write(0, 4, "更新时间")
        .map_err(|e| format!("Failed to write header: {:?}", e))?;

    // 设置列宽
    worksheet.set_column_width(0, 20)
        .map_err(|e| format!("Failed to set column width: {:?}", e))?; // 名称列
    worksheet.set_column_width(1, 15)
        .map_err(|e| format!("Failed to set column width: {:?}", e))?; // 代码列
    worksheet.set_column_width(2, 30)
        .map_err(|e| format!("Failed to set column width: {:?}", e))?; // 数据列
    worksheet.set_column_width(3, 20)
        .map_err(|e| format!("Failed to set column width: {:?}", e))?; // 创建时间列
    worksheet.set_column_width(4, 20)
        .map_err(|e| format!("Failed to set column width: {:?}", e))?; // 更新时间列

    // 写入数据
    for (row_index, (name, code, data_str, create_time, update_time)) in data.iter().enumerate() {
        let current_row = row_index as u32 + 1;

        worksheet.write(current_row, 0, name)
            .map_err(|e| format!("Failed to write data: {:?}", e))?;
        worksheet.write(current_row, 1, code)
            .map_err(|e| format!("Failed to write data: {:?}", e))?;
        worksheet.write(current_row, 2, data_str)
            .map_err(|e| format!("Failed to write data: {:?}", e))?;

        // 格式化时间戳
        let create_time_str = format!("{}", *create_time);
        
        let update_time_str = format!("{}", *update_time);

        worksheet.write(current_row, 3, &create_time_str)
            .map_err(|e| format!("Failed to write time data: {:?}", e))?;
        worksheet.write(current_row, 4, &update_time_str)
            .map_err(|e| format!("Failed to write time data: {:?}", e))?;
    }

    // 保存文件
    match workbook.save(&output_path) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to save Excel file: {:?}", e)),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 运行Tauri应用程序
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            get_local_ip,
            get_http_port,
            set_file_path,
            insert_code_data,
            get_code_data,
            get_all_code_data,
            delete_code_data,
            clear_all_data,
            export_to_excel,
        ])
        .setup(|app_handle| {
            // 创建事件通道用于跨线程通讯
            let (event_sender, event_receiver) = mpsc::channel();
            
            // 启动HTTP服务器作为后台任务，传递事件发送器
            let event_sender_clone = event_sender.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    if let Err(err) = http_server::run_server(event_sender_clone).await {
                        eprintln!("HTTP server error: {}", err);
                    }
                });
            });
            
            // 在主线程中监听事件并发送到前端
            let app_handle = app_handle.handle();
            let app_handle_clone = app_handle.clone();
            std::thread::spawn(move || {
                loop {
                    match event_receiver.recv() {
                        Ok(event) => {
                            // 将事件发送到Tauri前端
                            if let Err(e) = app_handle_clone.emit(&event.event_type, &event.data) {
                                eprintln!("Failed to emit event to frontend: {}", e);
                            }
                        }
                        Err(_) => {
                            // 通道关闭，退出循环
                            break;
                        }
                    }
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
