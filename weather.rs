// Cargo.toml для этого проекта должен содержать:
// [dependencies]
// reqwest = { version = "0.12", features = ["json"] }
// serde_json = "1.0"
// tokio = { version = "1.0", features = ["full"] }

use reqwest;
use serde_json::Value;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("OPENWEATHER_API_KEY")
        .expect("Установите переменную окружения OPENWEATHER_API_KEY");
    
    let cities = vec!["Moscow", "Saint Petersburg", "Novosibirsk", "Yekaterinburg", "Kazan"];
    
    let client = reqwest::Client::new();
    
    println!("Температура в городах России (°C):\n{:-<50}", "");
    
    for city in cities {
        let url = format!(
            "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric&lang=ru",
            city, api_key
        );
        
        match client.get(&url).send().await {
            Ok(resp) => match resp.json::<Value>().await {
                Ok(json) => {
                    let temp = json["main"]["temp"].as_f64().unwrap_or(0.0);
                    let desc = json["weather"][0]["description"].as_str().unwrap_or("неизвестно");
                    let city_name = json["name"].as_str().unwrap_or(city);
                    
                    println!("{:<15} | {:>6.1}°C | {}", city_name, temp, desc);
                }
                Err(_) => println!("{:<15} | ошибка парсинга", city),
            },
            Err(_) => println!("{:<15} | нет связи", city),
        }
        
        // Чтобы не превышать лимиты API
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    }
    
    Ok(())
}
