use anyhow::Result;
use rand::Rng;
use std::time::Duration;
use tokio::time::sleep;

pub struct HumanSimulator {
    min_delay: u64,
    max_delay: u64,
    typing_speed: u64,
}

impl HumanSimulator {
    pub fn new() -> Self {
        Self {
            min_delay: 500,
            max_delay: 3000,
            typing_speed: 100,
        }
    }

    pub async fn random_delay(&self) -> Duration {
        let mut rng = rand::thread_rng();
        let delay = rng.gen_range(self.min_delay..=self.max_delay);
        let duration = Duration::from_millis(delay);
        sleep(duration).await;
        duration
    }

    pub async fn human_like_mouse_move(&self, from_x: i32, from_y: i32, to_x: i32, to_y: i32) -> Result<Vec<(i32, i32)>> {
        let mut path = Vec::new();
        let mut rng = rand::thread_rng();

        let steps = rng.gen_range(10..=30);
        let dx = (to_x - from_x) as f64;
        let dy = (to_y - from_y) as f64;

        for i in 0..=steps {
            let t = i as f64 / steps as f64;

            let eased_t = self.ease_in_out_cubic(t);

            let noise_x = rng.gen_range(-5.0..=5.0);
            let noise_y = rng.gen_range(-5.0..=5.0);

            let x = from_x as f64 + dx * eased_t + noise_x;
            let y = from_y as f64 + dy * eased_t + noise_y;

            path.push((x as i32, y as i32));

            sleep(Duration::from_millis(10)).await;
        }

        path.push((to_x, to_y));
        Ok(path)
    }

    pub async fn human_like_typing(&self, text: &str) -> Result<String> {
        let mut result = String::new();
        let mut rng = rand::thread_rng();

        for ch in text.chars() {
            result.push(ch);

            let base_delay = self.typing_speed;
            let variation = rng.gen_range(0..=50);
            let delay = base_delay + variation;

            sleep(Duration::from_millis(delay)).await;

            if rng.gen_bool(0.05) {
                sleep(Duration::from_millis(rng.gen_range(200..=500))).await;
            }
        }

        Ok(result)
    }

    pub async fn random_scroll_pattern(&self) -> Result<Vec<i32>> {
        let mut rng = rand::thread_rng();
        let mut pattern = Vec::new();

        let scroll_count = rng.gen_range(3..=8);

        for _ in 0..scroll_count {
            let amount = rng.gen_range(100..=500);
            pattern.push(amount);

            sleep(Duration::from_millis(rng.gen_range(500..=2000))).await;

            if rng.gen_bool(0.3) {
                let back_amount = rng.gen_range(50..=150);
                pattern.push(-back_amount);
                sleep(Duration::from_millis(rng.gen_range(300..=800))).await;
            }
        }

        Ok(pattern)
    }

    pub async fn simulate_reading_time(&self, text_length: usize) -> Duration {
        let words = text_length / 5;
        let wpm = 250;
        let reading_time = (words * 60 / wpm) as u64;

        let mut rng = rand::thread_rng();
        let variation = rng.gen_range(0.8..=1.2);
        let actual_time = (reading_time as f64 * variation) as u64;

        let duration = Duration::from_secs(actual_time.max(1));
        sleep(duration).await;
        duration
    }

    fn ease_in_out_cubic(&self, t: f64) -> f64 {
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        }
    }

    pub fn generate_random_viewport() -> (i32, i32) {
        let mut rng = rand::thread_rng();
        let viewports = vec![
            (1920, 1080),
            (1366, 768),
            (1536, 864),
            (1440, 900),
            (1280, 720),
        ];

        let base = viewports[rng.gen_range(0..viewports.len())];

        let width = base.0 + rng.gen_range(-10..=10);
        let height = base.1 + rng.gen_range(-10..=10);

        (width, height)
    }
}