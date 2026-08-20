pub const CSS: &str = r#"
:root {
    --primary: #0B6AB0;
    --primary-light: #084387;
    --secondary: #F36B1C;
    --tertiary: #CE4912;
    --accent: #F8D605;
    --surface: #0f0f23;
    --surface-dim: #0a0e27;
    --surface-bright: #1a1f3a;
    --on-surface: #e0e7ff;
    --on-surface-variant: #a0aec0;
    --bg-primary: #0f1628;
    --bg-secondary: #1a1f3a;
    --bg-tertiary: #2d2a5f;
    --text-primary: #f8fafc;
    --text-secondary: #cbd5e1;
    --text-tertiary: #94a3b8;
    --border-color: #0B6AB0;
    --gradient-primary: linear-gradient(135deg, #042C71 0%, #0B6AB0 50%, #084387 100%);
    --gradient-header: linear-gradient(135deg, #084387 0%, #0B6AB0 100%);
    --gradient-accent: linear-gradient(135deg, #F36B1C 0%, #F8D605 100%);
    --color-success: #39ff14;
    --color-error: #CE4912;
    --color-warning: #F8D605;
    --shadow-sm: 0 2px 8px rgba(11, 106, 176, 0.15);
    --shadow-md: 0 8px 16px rgba(11, 106, 176, 0.25);
    --shadow-lg: 0 16px 32px rgba(11, 106, 176, 0.35);
}

@media (prefers-color-scheme: dark) {
    :root:not([data-theme="light"]) {
        --primary: #0B6AB0;
        --primary-light: #084387;
        --secondary: #F36B1C;
        --tertiary: #CE4912;
        --accent: #F8D605;
        --surface: #0f0f23;
        --surface-dim: #0a0e27;
        --surface-bright: #1a1f3a;
        --on-surface: #e0e7ff;
        --on-surface-variant: #a0aec0;
        --bg-primary: #0f1628;
        --bg-secondary: #1a1f3a;
        --bg-tertiary: #2d2a5f;
        --text-primary: #f8fafc;
        --text-secondary: #cbd5e1;
        --text-tertiary: #94a3b8;
        --border-color: #0B6AB0;
        --gradient-primary: linear-gradient(135deg, #042C71 0%, #0B6AB0 50%, #084387 100%);
        --gradient-header: linear-gradient(135deg, #084387 0%, #0B6AB0 100%);
        --gradient-accent: linear-gradient(135deg, #F36B1C 0%, #F8D605 100%);
    }
}

[data-theme="dark"] {
    --primary: #0B6AB0;
    --primary-light: #084387;
    --secondary: #F36B1C;
    --tertiary: #CE4912;
    --accent: #F8D605;
    --surface: #0f0f23;
    --surface-dim: #0a0e27;
    --surface-bright: #1a1f3a;
    --on-surface: #e0e7ff;
    --on-surface-variant: #a0aec0;
    --bg-primary: #0f1628;
    --bg-secondary: #1a1f3a;
    --bg-tertiary: #2d2a5f;
    --text-primary: #f8fafc;
    --text-secondary: #cbd5e1;
    --text-tertiary: #94a3b8;
    --border-color: #0B6AB0;
    --gradient-primary: linear-gradient(135deg, #042C71 0%, #0B6AB0 50%, #084387 100%);
    --gradient-header: linear-gradient(135deg, #084387 0%, #0B6AB0 100%);
    --gradient-accent: linear-gradient(135deg, #F36B1C 0%, #F8D605 100%);
}

* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Helvetica Neue', sans-serif;
    background: linear-gradient(135deg, #0a0e27 0%, #1a1f3a 50%, #0f1628 100%);
    min-height: 100vh;
    color: var(--text-primary);
    transition: background 0.3s ease, color 0.3s ease;
    margin: 0;
    padding: 0;
}

.container {
    width: 100%;
    height: 100vh;
    background: var(--surface);
    overflow: hidden;
    animation: slideUp 0.6s cubic-bezier(0.4, 0, 0.2, 1);
    display: flex;
    flex-direction: column;
}

@keyframes slideUp {
    from {
        opacity: 0;
        transform: translateY(30px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}

header {
    background: var(--gradient-header);
    color: white;
    padding: 20px 40px;
    text-align: left;
    box-shadow: 0 4px 12px rgba(11, 106, 176, 0.3);
}

header h1 {
    font-size: clamp(1.6rem, 3vw, 2.2rem);
    margin-bottom: 4px;
    font-weight: 700;
    letter-spacing: 1px;
    text-shadow: 0 0 20px rgba(11, 106, 176, 0.5);
}

header p {
    font-size: clamp(0.8rem, 1.2vw, 0.88rem);
    opacity: 0.95;
    font-weight: 500;
    letter-spacing: 0.3px;
    text-shadow: 0 0 10px rgba(248, 214, 5, 0.3);
}

.search-section {
    padding: 16px clamp(24px, 5vw, 60px) 20px clamp(24px, 5vw, 60px);
    background: linear-gradient(135deg, var(--bg-secondary) 0%, var(--bg-tertiary) 100%);
    border-bottom: 2px solid var(--accent);
    box-shadow: inset 0 1px 0 rgba(57, 255, 20, 0.1), 0 4px 12px rgba(11, 106, 176, 0.2);
}

.search-box {
    display: flex;
    gap: 14px;
    margin-bottom: 12px;
    max-width: 900px;
    margin-left: auto;
    margin-right: auto;
    flex-wrap: wrap;
    justify-content: center;
}

.search-input {
    flex: 1;
    min-width: 240px;
    padding: 16px 24px;
    border: 2px solid var(--primary);
    border-radius: 10px;
    font-size: 1rem;
    background: var(--bg-primary);
    color: var(--text-primary);
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    font-weight: 500;
    box-shadow: 0 0 16px rgba(11, 106, 176, 0.15);
}

.search-input::placeholder {
    color: var(--text-tertiary);
    font-weight: 400;
}

.search-input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 24px rgba(11, 106, 176, 0.4), 0 0 0 4px rgba(248, 214, 5, 0.15);
    background: var(--bg-primary);
}

.search-btn {
    padding: 16px 42px;
    background: var(--gradient-accent);
    color: #0f0f23;
    border: 2px solid var(--accent);
    border-radius: 10px;
    font-size: 1rem;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    box-shadow: 0 0 20px rgba(248, 214, 5, 0.4), var(--shadow-md);
    white-space: nowrap;
    letter-spacing: 0.6px;
    text-transform: uppercase;
}

.search-btn:hover {
    transform: translateY(-3px) scale(1.02);
    box-shadow: 0 0 30px rgba(248, 214, 5, 0.6), 0 0 20px rgba(243, 107, 28, 0.4), var(--shadow-lg);
}

.search-btn:active {
    transform: translateY(-1px);
}

.search-hint {
    color: var(--text-tertiary);
    font-size: 0.875rem;
    text-align: center;
    margin: 0;
    padding: 0 20px;
    font-weight: 500;
}

main {
    padding: clamp(24px, 3vw, 40px);
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    overflow-y: auto;
}

.weather-info {
    text-align: center;
    margin-bottom: 24px;
    animation: fadeIn 0.6s cubic-bezier(0.4, 0, 0.2, 1);
}

@keyframes fadeIn {
    from {
        opacity: 0;
    }
    to {
        opacity: 1;
    }
}

.weather-info h2 {
    font-size: clamp(1.8rem, 4vw, 2.6rem);
    color: var(--text-primary);
    margin-bottom: 16px;
    font-weight: 500;
    letter-spacing: 0.2px;
}

.timestamp {
    color: var(--text-secondary);
    font-size: clamp(0.85rem, 1.5vw, 0.95rem);
    margin: 10px 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    flex-wrap: wrap;
    font-weight: 500;
}

.countdown {
    color: var(--accent);
    font-weight: 700;
    font-size: 1rem;
    display: inline-block;
    padding: 10px 20px;
    background: rgba(248, 214, 5, 0.1);
    border: 2px solid var(--accent);
    border-radius: 8px;
    margin-top: 16px;
    box-shadow: 0 0 16px rgba(248, 214, 5, 0.3), inset 0 0 8px rgba(248, 214, 5, 0.08);
    text-shadow: 0 0 8px rgba(248, 214, 5, 0.6);
    font-family: 'Courier New', monospace;
    letter-spacing: 1px;
}

.metrics-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
    gap: clamp(18px, 3vw, 28px);
    margin-bottom: 16px;
    width: 100%;
}

.metric-card {
    background: linear-gradient(135deg, var(--bg-secondary) 0%, var(--bg-tertiary) 100%);
    border: 2px solid var(--primary);
    border-radius: 14px;
    padding: clamp(24px, 4vw, 40px);
    text-align: center;
    box-shadow: 0 0 20px rgba(11, 106, 176, 0.2), var(--shadow-sm);
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    animation: slideUp 0.6s cubic-bezier(0.4, 0, 0.2, 1) backwards;
    position: relative;
    overflow: hidden;
}

.metric-card::before {
    content: '';
    position: absolute;
    top: 0;
    left: -100%;
    width: 100%;
    height: 2px;
    background: linear-gradient(90deg, transparent, var(--accent), transparent);
    animation: shimmer 3s infinite;
}

@keyframes shimmer {
    0% { left: -100%; }
    100% { left: 100%; }
}

.metric-card:nth-child(1) { animation-delay: 0.1s; }
.metric-card:nth-child(2) { animation-delay: 0.2s; }
.metric-card:nth-child(3) { animation-delay: 0.3s; }
.metric-card:nth-child(4) { animation-delay: 0.4s; }

.metric-card:hover {
    transform: translateY(-8px) scale(1.02);
    box-shadow: 0 0 30px rgba(11, 106, 176, 0.5), 0 0 16px rgba(248, 214, 5, 0.3), var(--shadow-lg);
    border-color: var(--accent);
}

.metric-icon {
    font-size: clamp(2.2rem, 5vw, 3.2rem);
    margin-bottom: 12px;
    display: block;
    line-height: 1;
}

.metric-label {
    font-size: clamp(0.7rem, 1.2vw, 0.8rem);
    color: var(--text-tertiary);
    text-transform: uppercase;
    letter-spacing: 1.2px;
    margin-bottom: 12px;
    font-weight: 600;
}

.metric-value {
    font-size: clamp(1.8rem, 4vw, 2.6rem);
    font-weight: 500;
    color: var(--text-primary);
    line-height: 1.2;
}

.metric-unit {
    font-size: clamp(0.8rem, 1.5vw, 0.95rem);
    color: var(--text-secondary);
    margin-top: 8px;
    font-weight: 500;
}

.loading {
    text-align: center;
    font-size: clamp(1rem, 2vw, 1.1rem);
    color: var(--text-secondary);
    padding: clamp(60px, 10vw, 120px) 20px;
}

.spinner {
    display: inline-block;
    width: 64px;
    height: 64px;
    margin-bottom: 28px;
    border: 4px solid var(--border-color);
    border-top: 4px solid var(--primary);
    border-radius: 50%;
    animation: spin 1.2s linear infinite;
}

@keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
}

.error {
    background: linear-gradient(135deg, var(--bg-secondary) 0%, var(--bg-tertiary) 100%);
    border: 2px solid var(--secondary);
    border-radius: 16px;
    padding: clamp(32px, 6vw, 48px);
    color: var(--text-primary);
    text-align: center;
    animation: slideUp 0.6s cubic-bezier(0.4, 0, 0.2, 1);
    box-shadow: 0 0 24px rgba(243, 107, 28, 0.25);
}

.error-icon {
    font-size: clamp(3rem, 8vw, 4.8rem);
    margin-bottom: 24px;
    display: block;
    line-height: 1;
}

.error h3 {
    font-size: clamp(1.4rem, 3vw, 2rem);
    margin-bottom: 16px;
    color: var(--secondary);
    font-weight: 700;
    letter-spacing: 0.5px;
    text-shadow: 0 0 12px rgba(243, 107, 28, 0.4);
}

.error p {
    font-size: clamp(0.95rem, 1.5vw, 1.1rem);
    color: var(--text-secondary);
    margin-bottom: 32px;
    line-height: 1.7;
    font-weight: 500;
}

.retry-btn {
    padding: 16px 42px;
    background: linear-gradient(135deg, #F36B1C 0%, #CE4912 100%);
    color: white;
    border: 2px solid var(--secondary);
    border-radius: 10px;
    font-size: 1rem;
    font-weight: 700;
    cursor: pointer;
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    box-shadow: 0 0 20px rgba(243, 107, 28, 0.4);
    letter-spacing: 0.6px;
    text-transform: uppercase;
}

.retry-btn:hover {
    transform: translateY(-3px) scale(1.02);
    box-shadow: 0 0 30px rgba(243, 107, 28, 0.6), 0 0 20px rgba(206, 73, 18, 0.3);
}

.info-text {
    text-align: center;
    color: var(--text-tertiary);
    font-size: clamp(0.85rem, 1.5vw, 0.95rem);
    margin-top: 28px;
    font-weight: 500;
}

footer {
    background: linear-gradient(135deg, var(--bg-secondary) 0%, var(--bg-tertiary) 100%);
    border-top: 2px solid var(--accent);
    padding: clamp(18px, 3vw, 28px);
    text-align: center;
    color: var(--text-tertiary);
    font-size: 0.85rem;
    font-weight: 600;
    box-shadow: inset 0 2px 8px rgba(11, 106, 176, 0.1), inset 0 0 12px rgba(248, 214, 5, 0.05);
    letter-spacing: 0.3px;
}

@media (max-width: 640px) {

    header {
        padding: 36px 24px;
    }

    .search-box {
        flex-direction: column;
        gap: 12px;
        margin-bottom: 16px;
    }

    .search-input {
        min-width: auto;
    }

    .metrics-grid {
        grid-template-columns: repeat(2, 1fr);
        gap: 14px;
    }

    .metric-card {
        padding: 18px 12px;
        border-radius: 14px;
    }

    main {
        padding: 24px 16px;
    }

    .weather-info {
        margin-bottom: 24px;
    }
}

@media (min-width: 768px) and (max-width: 1024px) {
    .metrics-grid {
        grid-template-columns: repeat(3, 1fr);
        gap: 20px;
    }

    main {
        padding: 40px 32px;
    }
}

@media (min-width: 1025px) {
    .container {
        display: grid;
        grid-template-rows: auto auto 1fr auto;
    }

    header {
        padding: 24px 56px;
        display: flex;
        align-items: center;
        justify-content: flex-start;
        gap: 40px;
        flex-wrap: nowrap;
        grid-row: 1;
        background: var(--gradient-header);
        border-bottom: 2px solid var(--accent);
    }

    header h1 {
        margin-bottom: 0;
        white-space: nowrap;
        flex-shrink: 0;
    }

    header p {
        display: none;
    }

    .search-section {
        grid-row: 1;
        display: flex;
        align-items: center;
        justify-content: flex-end;
        padding: 16px 56px;
        background: var(--gradient-header);
        border: none;
        box-shadow: none;
        flex: 1;
    }

    .search-box {
        max-width: 600px;
        margin: 0;
        margin-bottom: 0;
        gap: 12px;
        flex-wrap: nowrap;
        display: flex;
        justify-content: flex-end;
    }

    .search-input {
        flex: 0 1 400px;
    }

    .search-hint {
        display: none;
    }

    main {
        grid-row: 2;
        padding: 36px 56px;
    }

    .metrics-grid {
        grid-template-columns: repeat(4, 1fr);
        gap: 24px;
    }

    .metric-card {
        padding: 32px 24px;
    }
}
"#;
