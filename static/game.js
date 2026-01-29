const canvas = document.getElementById('game-canvas');
const ctx = canvas.getContext('2d');
const flagCountEl = document.getElementById('flag-count');
const winMessage = document.getElementById('win-message');
const resetBtn = document.getElementById('reset-btn');

// Canvas setup
const CANVAS_WIDTH = 800;
const CANVAS_HEIGHT = 600;
canvas.width = CANVAS_WIDTH;
canvas.height = CANVAS_HEIGHT;

// Game state (synced with server)
let gameState = {
    flags: [],
    ley_lines: [],
    won: false,
    crystal_position: null
};

// Animation state
let crystalGlow = 0;
let animationFrame = 0;

// Isometric projection helpers
function toIso(x, y) {
    // Simple isometric-like projection for visual effect
    const isoX = x;
    const isoY = y * 0.8 + 50;
    return { x: isoX, y: isoY };
}

// Draw the grass field
function drawField() {
    // Create gradient for grass
    const gradient = ctx.createLinearGradient(0, 0, 0, CANVAS_HEIGHT);
    gradient.addColorStop(0, '#2d5a27');
    gradient.addColorStop(1, '#1a3d15');

    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);

    // Add grass texture
    ctx.fillStyle = 'rgba(50, 100, 50, 0.3)';
    for (let i = 0; i < 100; i++) {
        const x = Math.random() * CANVAS_WIDTH;
        const y = Math.random() * CANVAS_HEIGHT;
        ctx.fillRect(x, y, 2, 8);
    }
}

// Draw ley lines
function drawLeyLines() {
    if (gameState.ley_lines.length === 0) return;

    ctx.strokeStyle = gameState.won ? '#ffd700' : '#7b68ee';
    ctx.lineWidth = gameState.won ? 4 : 2;
    ctx.shadowColor = gameState.won ? '#ffd700' : '#9d4edd';
    ctx.shadowBlur = gameState.won ? 20 : 10;

    for (const [a, b] of gameState.ley_lines) {
        const p1 = toIso(gameState.flags[a].x, gameState.flags[a].y);
        const p2 = toIso(gameState.flags[b].x, gameState.flags[b].y);

        ctx.beginPath();
        ctx.moveTo(p1.x, p1.y);
        ctx.lineTo(p2.x, p2.y);
        ctx.stroke();
    }

    ctx.shadowBlur = 0;
}

// Draw a flag
function drawFlag(point, index) {
    const iso = toIso(point.x, point.y);
    const x = iso.x;
    const y = iso.y;

    // Flag pole
    ctx.strokeStyle = '#8b4513';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x, y - 40);
    ctx.stroke();

    // Flag (yellow triangle)
    ctx.fillStyle = '#ffd700';
    ctx.shadowColor = '#ffd700';
    ctx.shadowBlur = 5;
    ctx.beginPath();
    ctx.moveTo(x, y - 40);
    ctx.lineTo(x + 25, y - 32);
    ctx.lineTo(x, y - 24);
    ctx.closePath();
    ctx.fill();
    ctx.shadowBlur = 0;

    // Base
    ctx.fillStyle = '#654321';
    ctx.beginPath();
    ctx.ellipse(x, y, 8, 4, 0, 0, Math.PI * 2);
    ctx.fill();
}

// Draw the crystal (when won)
function drawCrystal() {
    if (!gameState.won || !gameState.crystal_position) return;

    const iso = toIso(gameState.crystal_position.x, gameState.crystal_position.y);
    const x = iso.x;
    const y = iso.y;

    // Animated glow
    crystalGlow = (Math.sin(animationFrame * 0.05) + 1) * 0.5;

    // Outer glow
    const gradient = ctx.createRadialGradient(x, y - 20, 0, x, y - 20, 60);
    gradient.addColorStop(0, `rgba(255, 215, 0, ${0.3 + crystalGlow * 0.3})`);
    gradient.addColorStop(1, 'rgba(255, 215, 0, 0)');
    ctx.fillStyle = gradient;
    ctx.fillRect(x - 60, y - 80, 120, 120);

    // Crystal body
    ctx.fillStyle = '#e6e6fa';
    ctx.shadowColor = '#ffd700';
    ctx.shadowBlur = 30;

    // Main crystal shape
    ctx.beginPath();
    ctx.moveTo(x, y - 50);          // Top point
    ctx.lineTo(x - 15, y - 25);     // Upper left
    ctx.lineTo(x - 10, y);          // Lower left
    ctx.lineTo(x + 10, y);          // Lower right
    ctx.lineTo(x + 15, y - 25);     // Upper right
    ctx.closePath();
    ctx.fill();

    // Crystal highlight
    ctx.fillStyle = 'rgba(255, 255, 255, 0.5)';
    ctx.beginPath();
    ctx.moveTo(x, y - 50);
    ctx.lineTo(x - 8, y - 30);
    ctx.lineTo(x, y - 35);
    ctx.closePath();
    ctx.fill();

    ctx.shadowBlur = 0;
}

// Main render function
function render() {
    ctx.clearRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);

    drawField();
    drawLeyLines();

    // Draw flags
    for (let i = 0; i < gameState.flags.length; i++) {
        drawFlag(gameState.flags[i], i);
    }

    drawCrystal();

    // Update UI
    flagCountEl.textContent = gameState.flags.length;

    if (gameState.won) {
        winMessage.classList.remove('hidden');
    } else {
        winMessage.classList.add('hidden');
    }

    animationFrame++;
    requestAnimationFrame(render);
}

// Convert canvas click to game coordinates
function canvasToGame(canvasX, canvasY) {
    // Reverse the isometric transform
    const y = (canvasY - 50) / 0.8;
    const x = canvasX;
    return { x, y };
}

// API calls
async function fetchState() {
    const response = await fetch('/api/state');
    gameState = await response.json();
}

async function placeFlag(x, y) {
    const response = await fetch('/api/flag', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ x, y })
    });
    gameState = await response.json();
}

async function resetGame() {
    const response = await fetch('/api/reset', {
        method: 'POST'
    });
    gameState = await response.json();
}

// Event listeners
canvas.addEventListener('click', async (e) => {
    if (gameState.won) return;

    const rect = canvas.getBoundingClientRect();
    const canvasX = e.clientX - rect.left;
    const canvasY = e.clientY - rect.top;
    const { x, y } = canvasToGame(canvasX, canvasY);

    await placeFlag(x, y);
});

resetBtn.addEventListener('click', async () => {
    await resetGame();
});

// Initialize
async function init() {
    await fetchState();
    render();
}

init();
