use anyhow::Result;

pub struct StealthMode;

impl StealthMode {
    pub fn get_stealth_script() -> &'static str {
        r#"
        // Remove webdriver property
        Object.defineProperty(navigator, 'webdriver', {
            get: () => undefined
        });

        // Override chrome property
        window.chrome = {
            runtime: {},
        };

        // Override permissions
        const originalQuery = window.navigator.permissions.query;
        window.navigator.permissions.query = (parameters) => (
            parameters.name === 'notifications' ?
                Promise.resolve({ state: Notification.permission }) :
                originalQuery(parameters)
        );

        // Override plugins
        Object.defineProperty(navigator, 'plugins', {
            get: () => [1, 2, 3, 4, 5],
        });

        // Override languages
        Object.defineProperty(navigator, 'languages', {
            get: () => ['en-US', 'en'],
        });

        // WebGL Vendor
        const getParameter = WebGLRenderingContext.prototype.getParameter;
        WebGLRenderingContext.prototype.getParameter = function(parameter) {
            if (parameter === 37445) {
                return 'Intel Inc.';
            }
            if (parameter === 37446) {
                return 'Intel Iris OpenGL Engine';
            }
            return getParameter(parameter);
        };

        // Canvas fingerprint protection
        const toBlob = HTMLCanvasElement.prototype.toBlob;
        const toDataURL = HTMLCanvasElement.prototype.toDataURL;
        const getImageData = CanvasRenderingContext2D.prototype.getImageData;

        HTMLCanvasElement.prototype.toBlob = function(callback, type, quality) {
            return toBlob.call(this, callback, type, quality);
        };

        HTMLCanvasElement.prototype.toDataURL = function(type, quality) {
            return toDataURL.call(this, type, quality);
        };

        CanvasRenderingContext2D.prototype.getImageData = function(x, y, w, h) {
            return getImageData.call(this, x, y, w, h);
        };

        'Stealth mode activated';
        "#
    }

    pub fn get_user_agents() -> Vec<&'static str> {
        vec![
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        ]
    }

    pub fn get_random_user_agent() -> String {
        use rand::seq::SliceRandom;
        let agents = Self::get_user_agents();
        agents.choose(&mut rand::thread_rng())
            .unwrap_or(&agents[0])
            .to_string()
    }

    pub fn get_browser_args() -> Vec<String> {
        vec![
            "--disable-blink-features=AutomationControlled".to_string(),
            "--exclude-switches=enable-automation".to_string(),
            "--disable-gpu".to_string(),
            "--no-sandbox".to_string(),
            "--disable-dev-shm-usage".to_string(),
            "--disable-http2".to_string(),
            "--disable-web-security".to_string(),
            "--disable-features=IsolateOrigins,site-per-process".to_string(),
            "--window-size=1920,1080".to_string(),
            "--start-maximized".to_string(),
            format!("--user-agent={}", Self::get_random_user_agent()),
        ]
    }

    pub fn apply_evasions() -> Result<Vec<String>> {
        Ok(vec![
            Self::get_stealth_script().to_string(),
            Self::hide_automation_indicators(),
            Self::randomize_viewport(),
            Self::spoof_timezone(),
        ])
    }

    fn hide_automation_indicators() -> String {
        r#"
        // Hide automation indicators
        delete window.cdc_adoQpoasnfa76pfcZLmcfl_Array;
        delete window.cdc_adoQpoasnfa76pfcZLmcfl_Promise;
        delete window.cdc_adoQpoasnfa76pfcZLmcfl_Symbol;
        "#.to_string()
    }

    fn randomize_viewport() -> String {
        r#"
        // Randomize viewport slightly
        Object.defineProperty(window.screen, 'width', {
            get: () => 1920 + Math.floor(Math.random() * 10)
        });
        Object.defineProperty(window.screen, 'height', {
            get: () => 1080 + Math.floor(Math.random() * 10)
        });
        "#.to_string()
    }

    fn spoof_timezone() -> String {
        r#"
        // Spoof timezone
        Date.prototype.getTimezoneOffset = function() {
            return -540; // Korea Standard Time
        };
        "#.to_string()
    }
}