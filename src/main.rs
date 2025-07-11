use dotenv;
use std::error::Error;
use std::process::{Command, Stdio};

use serde::Deserialize;
use reqwest;

// Weather data structure for OpenWeatherMap API response (only parts needed)
#[derive(Debug, Deserialize)]
struct WeatherResponse {
    name: String,
    weather: Vec<Weather>,
    main: Main,
}

#[derive(Debug, Deserialize)]
struct Weather {
    description: String,
}

#[derive(Debug, Deserialize)]
struct Main {
    temp: f32,
    humidity: u8,
}

async fn get_daily_weather(city: &str, api_key: &str) -> Result<WeatherResponse, Box<dyn Error>> {
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=imperial",
        city, api_key
    );
    let response = reqwest::get(&url).await?;
    let weather: WeatherResponse = response.json().await?;
    Ok(weather)
}

// Display the weather in Rofi
fn display_weather_in_rofi(weather: &WeatherResponse) -> Result<(), Box<dyn Error>> {
    let msg = format!(
        "City: {}\nWeather: {}\nTemperature: {}°F\nHumidity: {}%",
        weather.name,
        weather.weather.first().map(|w| w.description.as_str()).unwrap_or("Unknown"),
        weather.main.temp,
        weather.main.humidity
    );

    // Call rofi in dmenu mode
    // Use the Catppuccin Mocha theme colors for rofi
    // You can see https://github.com/catppuccin/rofi for reference color values
    // A simpler, more basic rofi theme
    let mut child = Command::new("rofi")
        .arg("-dmenu")
        .arg("-p")
        .arg("Weather")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;

    if let Some(stdin) = child.stdin.as_mut() {
        use std::io::Write;
        stdin.write_all(msg.as_bytes())?;
    }

    child.wait()?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok();
    let api_key = std::env::var("OPENWEATHERMAP_API_KEY")
        .map_err(|_| "OPENWEATHERMAP_API_KEY environment variable not set. \
            Please set it in a .env file or as an environment variable. \
            Get your API key from https://openweathermap.org/api")?;

    // You can change this or take from user input
    // Offer a searchable menu of cities to the user with rofi
    let cities = [
        "Bengaluru,IN",
        "Boulder,US",      // Colorado Boulder
        "Florida,US",
        "Arizona,US",
    ].join("\n");

    use std::io::Write;

    // Launch Rofi for city selection
    let mut rofi = Command::new("rofi")
        .arg("-dmenu")
        .arg("-p")
        .arg("Select City")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;

    {
        let stdin = rofi.stdin.as_mut().ok_or("Failed to open rofi stdin")?;
        stdin.write_all(cities.as_bytes())?;
    }

    let output = rofi.wait_with_output()?;
    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if selected.is_empty() {
        return Err("No city selected".into());
    }
    let city = selected;
    let weather: WeatherResponse = get_daily_weather(&city, &api_key).await?;
    display_weather_in_rofi(&weather)?;
    Ok(())
}
