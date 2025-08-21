use anyhow::{Ok, Result};
use rig::{
    parallel,
    pipeline::{self, Op, map, passthrough},
};

#[tokio::main]
async fn main() -> Result<()> {
    let result = match_pipeline((3, 5)).await?;
    println!("计算结果: {result}");

    let result = then_pipeline("kevin.yang@lianwei.com.cn").await?;

    println!("{result}");

    let result = complex_pipeline("Hello, kevin").await?;
    println!("{result}");
    Ok(())
}

async fn match_pipeline(input: (i32, i32)) -> Result<String> {
    let match_pipeline = pipeline::new()
        .map(|(x, y): (i32, i32)| x + y)
        .map(|sum: i32| sum * 2)
        .map(|result: i32| format!("result: {result}"));

    let result = match_pipeline.call(input).await;
    Ok(result)
}

async fn then_pipeline(input: &str) -> Result<String> {
    let async_pipeline = pipeline::new()
        .then(|email: String| async move { email.split("@").next().unwrap().to_string() })
        .then(|username: String| async move { format!("你好, {username}!") })
        .then(|greeting: String| async move {
            let now = chrono::Utc::now();

            format!("{} - 时间: {}", greeting, now.format("%H:%M:%S"))
        });
    let result = async_pipeline.call(input.to_string()).await;
    let result = format!("异步处理结果: {result}");
    Ok(result)
}

async fn complex_pipeline(input: &str) -> Result<String> {
    let complex_pipeline = pipeline::new()
        .map(|input: String| input.to_lowercase())
        .chain(parallel!(
            passthrough(),
            map(|s: String| s.len()),
            map(|s: String| s.chars().count())
        ))
        .map(|(original, length, char_count): (String, usize, usize)| {
            format!("原始输入: {original}\n 长度：{length}\n 字符数: {char_count}")
        });
    let result = complex_pipeline.call(input.to_string()).await;
    let result = format!("复杂 Pipeline 结果:\n {result}");
    Ok(result)
}
