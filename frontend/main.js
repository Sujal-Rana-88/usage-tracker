// frontend/main.js
import { invoke } from './node_modules/@tauri-apps/api/dist/tauri-api.mjs';
// const { invoke } = window.__TAURI__;
const todayButton = document.getElementById('today-button');
const weekButton = document.getElementById('week-button');
const rangeButton = document.getElementById('range-button');
const fakeDataButton = document.getElementById('fake-data-button');
const fromDateInput = document.getElementById('from-date');
const toDateInput = document.getElementById('to-date');
const statsListDiv = document.getElementById('stats-list');
const messageEl = document.getElementById('message');

// Helper to display messages to the user
function showMessage(text, isError = false) {
    messageEl.textContent = text;
    messageEl.className = isError ? 'message error' : 'message';
    messageEl.style.display = 'block';
}

function clearMessage() {
    messageEl.textContent = '';
    messageEl.style.display = 'none';
}

// Helper to format date for input fields (YYYY-MM-DDTHH:MM)
function formatDateTimeLocal(date) {
    const year = date.getFullYear();
    const month = String(date.getMonth() + 1).padStart(2, '0');
    const day = String(date.getDate()).padStart(2, '0');
    const hours = String(date.getHours()).padStart(2, '0');
    const minutes = String(date.getMinutes()).padStart(2, '0');
    return `${year}-${month}-${day}T${hours}:${minutes}`;
}

// Function to render stats
function renderStats(stats) {
    statsListDiv.innerHTML = ''; // Clear previous stats
    if (stats.length === 0) {
        statsListDiv.innerHTML = '<p>No usage recorded in this range.</p>';
        return;
    }

    const totalMinutes = stats.reduce((sum, stat) => sum + stat.minutes, 0);

    stats.forEach(stat => {
        const statItem = document.createElement('div');
        statItem.className = 'stat-item';

        const appName = document.createElement('strong');
        appName.textContent = stat.app_name;
        statItem.appendChild(appName);

        const duration = document.createElement('span');
        duration.className = 'duration';
        duration.textContent = `${stat.minutes.toFixed(1)} min`;
        statItem.appendChild(duration);

        const percentage = document.createElement('span');
        percentage.className = 'percentage';
        percentage.textContent = `${stat.percentage.toFixed(1)}%`;
        statItem.appendChild(percentage);

        const bar = document.createElement('div');
        bar.className = 'bar';
        const barFill = document.createElement('div');
        barFill.className = 'bar-fill';
        // Set width for the bar (can be a percentage or a fixed pixel value)
        barFill.style.width = `${stat.percentage}%`; 
        bar.appendChild(barFill);
        statItem.appendChild(bar);

        statsListDiv.appendChild(statItem);
    });
}

// --- Event Handlers for Buttons ---

// Show Today's Stats
todayButton.addEventListener('click', async () => {
    clearMessage();
    statsListDiv.innerHTML = '<p>Loading today\'s stats...</p>';
    try {
        const stats = await invoke('get_today_stats');
        renderStats(stats);
    } catch (error) {
        showMessage(`Error getting today's stats: ${error}`, true);
        statsListDiv.innerHTML = '<p>Failed to load data.</p>';
    }
});

// Show Last 7 Days Stats
weekButton.addEventListener('click', async () => {
    clearMessage();
    statsListDiv.innerHTML = '<p>Loading stats for the last 7 days...</p>';
    try {
        // We pass the 'top' argument as an object
        const stats = await invoke('get_week_stats', { top: 10 });
        renderStats(stats);
    } catch (error) {
        showMessage(`Error getting week stats: ${error}`, true);
        statsListDiv.innerHTML = '<p>Failed to load data.</p>';
    }
});

// Show Custom Range Stats
rangeButton.addEventListener('click', async () => {
    clearMessage();
    const fromStr = fromDateInput.value;
    const toStr = toDateInput.value;

    if (!fromStr || !toStr) {
        showMessage('Please select both a "From" and "To" date and time.', true);
        return;
    }

    // Convert local datetime-local string to the format Rust expects (YYYY-MM-DD HH:MM)
    const fromFormatted = fromStr.replace('T', ' ');
    const toFormatted = toStr.replace('T', ' ');

    statsListDiv.innerHTML = '<p>Loading stats for custom range...</p>';
    try {
        const stats = await invoke('get_range_stats', { 
            fromStr: fromFormatted, 
            toStr: toFormatted 
        });
        renderStats(stats);
    } catch (error) {
        showMessage(`Error getting range stats: ${error}`, true);
        statsListDiv.innerHTML = '<p>Failed to load data.</p>';
    }
});

// Generate Fake Data
fakeDataButton.addEventListener('click', async () => {
    clearMessage();
    try {
        const message = await invoke('generate_fake_data');
        showMessage(message, false);
        // Automatically refresh today's stats to show the new data
        todayButton.click();
    } catch (error) {
        showMessage(`Error generating fake data: ${error}`, true);
    }
});

// --- Run on App Load ---

// Set default date ranges when the page loads
window.addEventListener('DOMContentLoaded', () => {
    const now = new Date();
    const startOfDay = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0);

    fromDateInput.value = formatDateTimeLocal(startOfDay);
    toDateInput.value = formatDateTimeLocal(now);
});
