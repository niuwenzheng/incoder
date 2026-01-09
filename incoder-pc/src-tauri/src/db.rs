use dirs;
use rusqlite::{ffi, params, Connection, Error as SqliteError, Result};
use std::fs;

// 自定义插入结果类型
#[derive(Debug)]
pub enum InsertResult {
    Success,
    Duplicate,
    Error(String),
}

// 数据库连接函数
fn get_or_create_db_connection() -> Result<Connection> {
    // 获取应用数据目录
    let data_dir = match dirs::data_dir() {
        Some(dir) => dir.join("incoder-pc"),
        None => {
            // 返回错误 - 使用SqliteFailure错误
            return Err(SqliteError::SqliteFailure(
                ffi::Error {
                    code: ffi::ErrorCode::CannotOpen,
                    extended_code: 1,
                },
                Some("Failed to get data directory".to_string()),
            ));
        }
    };

    // 确保目录存在，如果不存在则创建
    if !data_dir.exists() {
        if let Err(e) = fs::create_dir_all(&data_dir) {
            // 打印错误信息
            eprintln!("Failed to create directory: {}", e);

            // 返回错误
            return Err(SqliteError::SqliteFailure(
                ffi::Error {
                    code: ffi::ErrorCode::CannotOpen,
                    extended_code: 1,
                },
                Some(format!("Failed to create directory: {}", e)),
            ));
        }
    }

    // 数据库文件路径
    let db_path = data_dir.join("incoder.db");

    // 连接数据库，如果不存在则创建
    let conn = Connection::open(db_path)?;

    // 创建表（如果不存在）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS code_data (
            name TEXT NOT NULL,
            code TEXT NOT NULL,
            data TEXT NOT NULL,
            create_time INTEGER NOT NULL,
            update_time INTEGER NOT NULL
        )",
        [],
    )?;

    Ok(conn)
}

// 插入或更新数据（带查重）
pub fn insert_code_data(name: &str, code: &str, data: &str) -> InsertResult {
    // 打印输入的值
    println!(
        "insert_code_data: name={}, code={}, data={}",
        name, code, data
    );

    let conn = match get_or_create_db_connection() {
        Ok(c) => c,
        Err(e) => return InsertResult::Error(format!("数据库连接失败: {}", e)),
    };

    // 查重：检查是否已存在相同的 name 和 code
    let existing: Result<Option<i64>> = conn
        .query_row(
            "SELECT 1 FROM code_data WHERE name = ?1 AND code = ?2 LIMIT 1",
            params![name, code],
            |row| row.get(0),
        )
        .map(Some)
        .or_else(|e| {
            if matches!(e, SqliteError::QueryReturnedNoRows) {
                Ok(None)
            } else {
                Err(e)
            }
        });

    match existing {
        Ok(Some(_)) => {
            println!("数据重复: name={}, code={}", name, code);
            return InsertResult::Duplicate;
        }
        Ok(None) => {
            // 数据不存在，继续插入
        }
        Err(e) => {
            return InsertResult::Error(format!("查询失败: {}", e));
        }
    }

    let current_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    // 插入新数据
    match conn.execute(
        "INSERT INTO code_data (name, code, data, create_time, update_time) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![name, code, data, current_time, current_time],
    ) {
        Ok(_) => InsertResult::Success,
        Err(e) => InsertResult::Error(format!("插入数据失败: {}", e)),
    }
}

// 根据name和code更新数据
pub fn update_code_data_by_name_and_code(name: &str, code: &str, data: &str) -> Result<bool> {
    let conn = get_or_create_db_connection()?;
    let current_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let changes = conn.execute(
        "UPDATE code_data SET data = ?, update_time = ? WHERE name = ? AND code = ?",
        params![data, current_time, name, code],
    )?;

    Ok(changes > 0)
}

// 根据name和code获取数据
pub fn get_code_data_by_name_and_code(
    name: &str,
    code: &str,
) -> Result<Option<(String, String, String, i64, i64)>> {
    let conn = get_or_create_db_connection()?;

    let mut stmt = conn.prepare(
        "SELECT name, code, data, create_time, update_time FROM code_data WHERE name = ? AND code = ?"
    )?;

    let result = stmt.query_row(params![name, code], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    });

    match result {
        Ok(data) => Ok(Some(data)),
        Err(SqliteError::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

// 获取所有数据
pub fn get_all_code_data() -> Result<Vec<(String, String, String, i64, i64)>> {
    let conn = get_or_create_db_connection()?;

    let mut stmt =
        conn.prepare("SELECT name, code, data, create_time, update_time FROM code_data")?;

    let results = stmt.query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })?;

    let mut vec = Vec::new();
    for item in results {
        vec.push(item?);
    }

    Ok(vec)
}

// 根据name和code删除数据
pub fn delete_code_data_by_name_and_code(name: &str, code: &str) -> Result<bool> {
    let conn = get_or_create_db_connection()?;

    let changes = conn.execute(
        "DELETE FROM code_data WHERE name = ? AND code = ?",
        params![name, code],
    )?;

    Ok(changes > 0)
}

// 清除所有数据
pub fn clear_all_data() -> Result<()> {
    println!("clear_all_data: 清空所有数据");

    let conn = get_or_create_db_connection()?;

    // 删除所有记录
    conn.execute("DELETE FROM code_data", [])?;

    Ok(())
}
