// 共享的数据类型定义
use serde::{Deserialize, Serialize};

// 数据请求结构体
#[derive(Clone, Serialize, Deserialize)]
pub struct DataRequest {
    pub name: String,
    pub code: String,
    pub data: String,
}

// 数据响应结构体
#[derive(Serialize)]
pub struct DataResponse {
    pub status: String,
    pub message: String,
    pub received: DataRequest,
}

// HTTP事件结构体
#[derive(Clone, Serialize)]
pub struct HttpEvent {
    pub event_type: String,
    pub data: DataRequest,
}