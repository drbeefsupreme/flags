const canvas = document.getElementById('game-canvas');
const ctx = canvas.getContext('2d');
const flagCountEl = document.getElementById('flag-count');
const cmiValueEl = document.getElementById('cmi-value');
const crystalCountEl = document.getElementById('crystal-count');
const resetBtn = document.getElementById('reset-btn');
const debugBtn = document.getElementById('debug-btn');

// Canvas setup
const CANVAS_WIDTH = 800;
const CANVAS_HEIGHT = 600;
canvas.width = CANVAS_WIDTH;
canvas.height = CANVAS_HEIGHT;

// Game state (synced with server)
let gameState = {
    flags: [],
    ley_lines: [],
    focus_points: [],
    crystals: [],
    cmi: 0,
    debug_mode: false
};

// Interaction state
let draggingFlag = null;
let mousePos = { x: 0, y: 0 };

// Animation state
let animationFrame = 0;

// Campground decorations (static, generated once)
let campgroundItems = [];

// Initialize campground decorations
function initCampground() {
    campgroundItems = [];

    // Tents
    const tentPositions = [
        { x: 80, y: 120 }, { x: 700, y: 100 }, { x: 650, y: 480 },
        { x: 100, y: 450 }, { x: 400, y: 80 }
    ];
    tentPositions.forEach(pos => {
        campgroundItems.push({ type: 'tent', ...pos, color: randomTentColor() });
    });

    // Camping chairs
    const chairPositions = [
        { x: 150, y: 200 }, { x: 620, y: 180 }, { x: 180, y: 380 },
        { x: 580, y: 420 }, { x: 350, y: 520 }
    ];
    chairPositions.forEach(pos => {
        campgroundItems.push({ type: 'chair', ...pos, rotation: Math.random() * Math.PI * 2 });
    });

    // Campfires
    campgroundItems.push({ type: 'campfire', x: 200, y: 300 });
    campgroundItems.push({ type: 'campfire', x: 550, y: 350 });

    // Trees
    const treePositions = [
        { x: 30, y: 50 }, { x: 770, y: 40 }, { x: 20, y: 550 },
        { x: 750, y: 560 }, { x: 400, y: 30 }
    ];
    treePositions.forEach(pos => {
        campgroundItems.push({ type: 'tree', ...pos, size: 0.8 + Math.random() * 0.4 });
    });

    // Coolers
    campgroundItems.push({ type: 'cooler', x: 130, y: 150 });
    campgroundItems.push({ type: 'cooler', x: 660, y: 140 });

    // Geodesic dome with big red crystal (centerpiece)
    campgroundItems.push({ type: 'dome', x: 400, y: 300 });
}

function randomTentColor() {
    const colors = ['#e07b39', '#3b82f6', '#22c55e', '#f59e0b', '#ec4899'];
    return colors[Math.floor(Math.random() * colors.length)];
}

// Isometric projection helpers
function toIso(x, y) {
    const isoX = x;
    const isoY = y * 0.85 + 30;
    return { x: isoX, y: isoY };
}

// Draw the grass field with psychedelic effects
function drawField() {
    const psychedelicIntensity = Math.min(gameState.cmi / 3, 1); // Max at CMI 3

    // Base grass gradient
    const gradient = ctx.createLinearGradient(0, 0, 0, CANVAS_HEIGHT);

    if (psychedelicIntensity > 0) {
        // Psychedelic colors shift over time
        const hueShift = (animationFrame * 0.5) % 360;
        const baseHue = 120 + psychedelicIntensity * 60 * Math.sin(hueShift * Math.PI / 180);
        gradient.addColorStop(0, `hsl(${baseHue}, ${40 + psychedelicIntensity * 30}%, ${25 + psychedelicIntensity * 10}%)`);
        gradient.addColorStop(1, `hsl(${baseHue - 20}, ${35 + psychedelicIntensity * 25}%, ${15 + psychedelicIntensity * 5}%)`);
    } else {
        gradient.addColorStop(0, '#2d5a27');
        gradient.addColorStop(1, '#1a3d15');
    }

    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);

    // Psychedelic patterns
    if (psychedelicIntensity > 0.2) {
        drawPsychedelicPatterns(psychedelicIntensity);
    }

    // Grass texture
    ctx.fillStyle = `rgba(50, 100, 50, ${0.3 - psychedelicIntensity * 0.2})`;
    for (let i = 0; i < 80; i++) {
        const x = (i * 37 + animationFrame * 0.1) % CANVAS_WIDTH;
        const y = (i * 23) % CANVAS_HEIGHT;
        ctx.fillRect(x, y, 2, 6 + Math.sin(i) * 2);
    }
}

function drawPsychedelicPatterns(intensity) {
    ctx.save();
    ctx.globalAlpha = intensity * 0.15;

    // Swirling circles
    for (let i = 0; i < 5; i++) {
        const cx = CANVAS_WIDTH / 2 + Math.cos(animationFrame * 0.02 + i) * 200;
        const cy = CANVAS_HEIGHT / 2 + Math.sin(animationFrame * 0.015 + i * 1.5) * 150;
        const radius = 100 + Math.sin(animationFrame * 0.03 + i) * 50;

        const hue = (animationFrame + i * 60) % 360;
        ctx.strokeStyle = `hsl(${hue}, 70%, 50%)`;
        ctx.lineWidth = 3;
        ctx.beginPath();
        ctx.arc(cx, cy, radius, 0, Math.PI * 2);
        ctx.stroke();
    }

    // Wavy lines
    if (intensity > 0.5) {
        ctx.lineWidth = 2;
        for (let i = 0; i < 3; i++) {
            ctx.strokeStyle = `hsla(${(animationFrame * 2 + i * 120) % 360}, 80%, 60%, ${intensity * 0.3})`;
            ctx.beginPath();
            for (let x = 0; x < CANVAS_WIDTH; x += 5) {
                const y = CANVAS_HEIGHT / 2 + Math.sin((x + animationFrame * 2) * 0.02 + i) * (50 + i * 30);
                if (x === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            }
            ctx.stroke();
        }
    }

    ctx.restore();
}

// Draw campground decorations
function drawCampground() {
    for (const item of campgroundItems) {
        const iso = toIso(item.x, item.y);

        switch (item.type) {
            case 'tent':
                drawTent(iso.x, iso.y, item.color);
                break;
            case 'chair':
                drawChair(iso.x, iso.y, item.rotation);
                break;
            case 'campfire':
                drawCampfire(iso.x, iso.y);
                break;
            case 'tree':
                drawTree(iso.x, iso.y, item.size);
                break;
            case 'cooler':
                drawCooler(iso.x, iso.y);
                break;
            case 'dome':
                drawGeodesicDome(iso.x, iso.y);
                break;
        }
    }
}

function drawTent(x, y, color) {
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.moveTo(x, y - 35);
    ctx.lineTo(x - 30, y);
    ctx.lineTo(x + 30, y);
    ctx.closePath();
    ctx.fill();

    // Door
    ctx.fillStyle = 'rgba(0,0,0,0.3)';
    ctx.beginPath();
    ctx.moveTo(x, y - 10);
    ctx.lineTo(x - 8, y);
    ctx.lineTo(x + 8, y);
    ctx.closePath();
    ctx.fill();

    // Outline
    ctx.strokeStyle = 'rgba(0,0,0,0.4)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(x, y - 35);
    ctx.lineTo(x - 30, y);
    ctx.lineTo(x + 30, y);
    ctx.closePath();
    ctx.stroke();
}

function drawChair(x, y, rotation) {
    ctx.save();
    ctx.translate(x, y);
    ctx.rotate(rotation);

    // Seat
    ctx.fillStyle = '#4a5568';
    ctx.fillRect(-10, -5, 20, 12);

    // Back
    ctx.fillStyle = '#2d3748';
    ctx.fillRect(-10, -15, 20, 12);

    // Legs
    ctx.strokeStyle = '#1a202c';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(-8, 7);
    ctx.lineTo(-10, 12);
    ctx.moveTo(8, 7);
    ctx.lineTo(10, 12);
    ctx.stroke();

    ctx.restore();
}

function drawCampfire(x, y) {
    // Stones
    ctx.fillStyle = '#555';
    const stoneAngles = [0, 0.8, 1.6, 2.4, 3.2, 4.0, 4.8, 5.6];
    stoneAngles.forEach(angle => {
        const sx = x + Math.cos(angle) * 15;
        const sy = y + Math.sin(angle) * 8;
        ctx.beginPath();
        ctx.ellipse(sx, sy, 6, 4, 0, 0, Math.PI * 2);
        ctx.fill();
    });

    // Logs
    ctx.fillStyle = '#5c4033';
    ctx.fillRect(x - 12, y - 3, 24, 6);
    ctx.fillRect(x - 8, y - 6, 16, 5);

    // Fire
    const flicker = Math.sin(animationFrame * 0.3) * 3;
    ctx.fillStyle = '#ff6b35';
    ctx.beginPath();
    ctx.moveTo(x, y - 25 - flicker);
    ctx.quadraticCurveTo(x - 10, y - 15, x - 8, y - 5);
    ctx.quadraticCurveTo(x, y - 10, x + 8, y - 5);
    ctx.quadraticCurveTo(x + 10, y - 15, x, y - 25 - flicker);
    ctx.fill();

    // Inner flame
    ctx.fillStyle = '#ffd93d';
    ctx.beginPath();
    ctx.moveTo(x, y - 18 - flicker * 0.5);
    ctx.quadraticCurveTo(x - 5, y - 12, x - 4, y - 6);
    ctx.quadraticCurveTo(x, y - 9, x + 4, y - 6);
    ctx.quadraticCurveTo(x + 5, y - 12, x, y - 18 - flicker * 0.5);
    ctx.fill();
}

function drawTree(x, y, size) {
    const s = size;

    // Trunk
    ctx.fillStyle = '#5c4033';
    ctx.fillRect(x - 5 * s, y - 20 * s, 10 * s, 25 * s);

    // Foliage layers
    ctx.fillStyle = '#228b22';
    ctx.beginPath();
    ctx.moveTo(x, y - 60 * s);
    ctx.lineTo(x - 25 * s, y - 20 * s);
    ctx.lineTo(x + 25 * s, y - 20 * s);
    ctx.closePath();
    ctx.fill();

    ctx.fillStyle = '#2e8b2e';
    ctx.beginPath();
    ctx.moveTo(x, y - 45 * s);
    ctx.lineTo(x - 20 * s, y - 15 * s);
    ctx.lineTo(x + 20 * s, y - 15 * s);
    ctx.closePath();
    ctx.fill();
}

function drawCooler(x, y) {
    // Body
    ctx.fillStyle = '#3b82f6';
    ctx.fillRect(x - 15, y - 12, 30, 18);

    // Lid
    ctx.fillStyle = '#60a5fa';
    ctx.fillRect(x - 16, y - 16, 32, 6);

    // Handle
    ctx.strokeStyle = '#1e40af';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(x - 10, y - 16);
    ctx.lineTo(x - 10, y - 20);
    ctx.lineTo(x + 10, y - 20);
    ctx.lineTo(x + 10, y - 16);
    ctx.stroke();
}

function drawGeodesicDome(x, y) {
    const R = 55;
    const H = 55;
    const yS = 0.4;

    // Generate ring vertices for the dome wireframe
    function makeRing(count, rFrac, hFrac, offset) {
        const verts = [];
        const r = R * rFrac;
        const squash = yS * (1 - hFrac * 0.4);
        const cy = y - H * hFrac;
        for (let i = 0; i < count; i++) {
            const a = (i / count) * Math.PI * 2 + offset;
            verts.push({
                x: x + Math.cos(a) * r,
                y: cy + Math.sin(a) * r * squash,
                depth: Math.sin(a)
            });
        }
        return verts;
    }

    const base = makeRing(10, 1.0, 0, 0);
    const mid = makeRing(8, 0.72, 0.38, Math.PI / 8);
    const top = makeRing(5, 0.38, 0.72, Math.PI / 10);
    const apex = { x: x, y: y - H, depth: 0 };

    ctx.save();
    ctx.lineWidth = 1;

    // Draw a wireframe edge with depth-based opacity
    function edge(v1, v2) {
        const d = (v1.depth + v2.depth) / 2;
        const a = (0.2 + Math.max(0, d) * 0.4).toFixed(2);
        ctx.strokeStyle = `rgba(160, 210, 250, ${a})`;
        ctx.beginPath();
        ctx.moveTo(v1.x, v1.y);
        ctx.lineTo(v2.x, v2.y);
        ctx.stroke();
    }

    // Draw ring edges
    function ring(verts) {
        for (let i = 0; i < verts.length; i++)
            edge(verts[i], verts[(i + 1) % verts.length]);
    }

    // Triangulate between two rings
    function connect(lower, upper) {
        for (let i = 0; i < upper.length; i++) {
            const li = Math.round((i / upper.length) * lower.length) % lower.length;
            edge(upper[i], lower[li]);
            edge(upper[i], lower[(li + 1) % lower.length]);
        }
    }

    ring(base);
    ring(mid);
    ring(top);
    connect(base, mid);
    connect(mid, top);
    for (const v of top) edge(v, apex);

    // Base platform (subtle ground circle)
    ctx.strokeStyle = 'rgba(160, 210, 250, 0.3)';
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.ellipse(x, y + 2, R + 5, (R + 5) * yS, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);

    ctx.restore();

    // Big red crystal at the dome center
    drawBigRedCrystal(x, y - H * 0.35);
}

function drawBigRedCrystal(x, y) {
    const rot = animationFrame * 0.02;
    const h = 30;
    const w = 14;

    // Project 4 vertical edges of a rotating square cross-section
    const edges = [];
    for (let i = 0; i < 4; i++) {
        const a = rot + (i / 4) * Math.PI * 2;
        edges.push({ px: Math.sin(a) * w, z: Math.cos(a) });
    }
    edges.sort((a, b) => a.z - b.z);

    ctx.save();

    // Pulsing red glow aura
    const pulse = (Math.sin(animationFrame * 0.04) + 1) * 0.5;
    const glow = ctx.createRadialGradient(x, y, 0, x, y, 50);
    glow.addColorStop(0, `rgba(255, 20, 20, ${(0.25 + pulse * 0.15).toFixed(2)})`);
    glow.addColorStop(0.6, `rgba(200, 0, 0, ${(0.1 + pulse * 0.05).toFixed(2)})`);
    glow.addColorStop(1, 'rgba(255, 0, 0, 0)');
    ctx.fillStyle = glow;
    ctx.fillRect(x - 50, y - 50, 100, 100);

    ctx.shadowColor = '#ff2222';
    ctx.shadowBlur = 20 + pulse * 15;

    // Draw facets back-to-front for correct overlap
    for (let i = 0; i < edges.length - 1; i++) {
        const e1 = edges[i];
        const e2 = edges[i + 1];
        const avgZ = (e1.z + e2.z) / 2;
        const brightness = avgZ * 0.3 + 0.5 + pulse * 0.15;
        const r = Math.floor(Math.min(255, 100 + brightness * 155));
        const g = Math.floor(Math.min(60, brightness * 30));
        const b = Math.floor(Math.min(60, brightness * 30));
        ctx.fillStyle = `rgb(${r}, ${g}, ${b})`;

        // Top pyramid facet
        ctx.beginPath();
        ctx.moveTo(x, y - h);
        ctx.lineTo(x + e1.px, y);
        ctx.lineTo(x + e2.px, y);
        ctx.closePath();
        ctx.fill();

        // Bottom pyramid facet
        ctx.beginPath();
        ctx.moveTo(x, y + h);
        ctx.lineTo(x + e1.px, y);
        ctx.lineTo(x + e2.px, y);
        ctx.closePath();
        ctx.fill();
    }

    // Specular highlight that moves with rotation
    ctx.fillStyle = `rgba(255, 150, 150, ${(0.25 + pulse * 0.15).toFixed(2)})`;
    const hx = Math.sin(rot + 0.4) * w * 0.4;
    ctx.beginPath();
    ctx.moveTo(x + hx, y - h * 0.7);
    ctx.lineTo(x + hx + w * 0.35, y - h * 0.15);
    ctx.lineTo(x + hx, y + h * 0.1);
    ctx.closePath();
    ctx.fill();

    ctx.restore();
}

// Draw ley lines
function drawLeyLines() {
    if (gameState.ley_lines.length === 0) return;

    const hasCrystals = gameState.crystals.length > 0;

    ctx.strokeStyle = hasCrystals ? '#9d4edd' : '#7b68ee';
    ctx.lineWidth = hasCrystals ? 3 : 2;
    ctx.shadowColor = hasCrystals ? '#9d4edd' : '#7b68ee';
    ctx.shadowBlur = hasCrystals ? 15 : 8;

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

    const isBeingDragged = draggingFlag === index;

    // Flag pole
    ctx.strokeStyle = '#8b4513';
    ctx.lineWidth = isBeingDragged ? 4 : 3;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x, y - 40);
    ctx.stroke();

    // Flag (yellow triangle)
    ctx.fillStyle = isBeingDragged ? '#ffea00' : '#ffd700';
    ctx.shadowColor = '#ffd700';
    ctx.shadowBlur = isBeingDragged ? 15 : 5;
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
    ctx.ellipse(x, y, isBeingDragged ? 10 : 8, isBeingDragged ? 5 : 4, 0, 0, Math.PI * 2);
    ctx.fill();
}

// Draw focus points (only in debug mode)
function drawFocusPoints() {
    if (!gameState.debug_mode) return;

    for (const fp of gameState.focus_points) {
        const iso = toIso(fp.position.x, fp.position.y);

        ctx.globalAlpha = 0.7;

        if (fp.captured) {
            ctx.fillStyle = '#00ff00';
        } else {
            ctx.fillStyle = '#ff00ff';
        }

        // Pulsing circle
        const pulse = Math.sin(animationFrame * 0.1) * 3;
        ctx.beginPath();
        ctx.arc(iso.x, iso.y, 8 + pulse, 0, Math.PI * 2);
        ctx.fill();

        // Direction indicator (if moving)
        if (!fp.captured) {
            ctx.strokeStyle = '#ff00ff';
            ctx.lineWidth = 2;
            ctx.beginPath();
            ctx.moveTo(iso.x, iso.y);
            ctx.lineTo(iso.x + fp.velocity.dx * 20, iso.y + fp.velocity.dy * 20 * 0.85);
            ctx.stroke();
        }

        ctx.globalAlpha = 1;
    }
}

// Draw crystals
function drawCrystals() {
    for (const crystal of gameState.crystals) {
        const iso = toIso(crystal.position.x, crystal.position.y);
        const x = iso.x;
        const y = iso.y;

        // Size based on regularity (0.5 to 1.5 scale)
        const scale = 0.5 + crystal.size;

        // Animated glow
        const glowIntensity = (Math.sin(animationFrame * 0.05 + crystal.id) + 1) * 0.5;

        // Outer glow
        const gradient = ctx.createRadialGradient(x, y - 20 * scale, 0, x, y - 20 * scale, 60 * scale);
        gradient.addColorStop(0, `rgba(255, 215, 0, ${0.3 + glowIntensity * 0.3})`);
        gradient.addColorStop(0.5, `rgba(157, 78, 221, ${0.2 + glowIntensity * 0.2})`);
        gradient.addColorStop(1, 'rgba(255, 215, 0, 0)');
        ctx.fillStyle = gradient;
        ctx.fillRect(x - 60 * scale, y - 80 * scale, 120 * scale, 120 * scale);

        // Crystal body
        ctx.fillStyle = `hsl(${270 + glowIntensity * 30}, 70%, ${70 + glowIntensity * 15}%)`;
        ctx.shadowColor = '#ffd700';
        ctx.shadowBlur = 20 + glowIntensity * 20;

        // Main crystal shape (scaled)
        ctx.beginPath();
        ctx.moveTo(x, y - 50 * scale);
        ctx.lineTo(x - 15 * scale, y - 25 * scale);
        ctx.lineTo(x - 10 * scale, y);
        ctx.lineTo(x + 10 * scale, y);
        ctx.lineTo(x + 15 * scale, y - 25 * scale);
        ctx.closePath();
        ctx.fill();

        // Crystal highlight
        ctx.fillStyle = 'rgba(255, 255, 255, 0.5)';
        ctx.beginPath();
        ctx.moveTo(x, y - 50 * scale);
        ctx.lineTo(x - 8 * scale, y - 30 * scale);
        ctx.lineTo(x, y - 35 * scale);
        ctx.closePath();
        ctx.fill();

        ctx.shadowBlur = 0;
    }
}

// Main render function
function render() {
    ctx.clearRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);

    drawField();
    drawCampground();
    drawLeyLines();

    // Draw flags
    for (let i = 0; i < gameState.flags.length; i++) {
        drawFlag(gameState.flags[i], i);
    }

    drawCrystals();
    drawFocusPoints();

    // Update UI
    flagCountEl.textContent = gameState.flags.length;
    cmiValueEl.textContent = gameState.cmi.toFixed(2);
    crystalCountEl.textContent = gameState.crystals.length;

    animationFrame++;
    requestAnimationFrame(render);
}

// Convert canvas click to game coordinates
function canvasToGame(canvasX, canvasY) {
    const y = (canvasY - 30) / 0.85;
    const x = canvasX;
    return { x, y };
}

// Find flag at position
function findFlagAt(gameX, gameY) {
    const threshold = 25;
    for (let i = gameState.flags.length - 1; i >= 0; i--) {
        const flag = gameState.flags[i];
        const dx = flag.x - gameX;
        const dy = flag.y - gameY;
        if (Math.sqrt(dx * dx + dy * dy) < threshold) {
            return i;
        }
    }
    return -1;
}

// API calls
async function fetchState() {
    const response = await fetch('/api/state');
    gameState = await response.json();
    updateDebugButton();
}

async function placeFlag(x, y) {
    const response = await fetch('/api/flag', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ x, y })
    });
    gameState = await response.json();
}

async function updateFlagPosition(index, x, y) {
    const response = await fetch('/api/flag/update', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ index, x, y })
    });
    gameState = await response.json();
}

async function removeFlag(index) {
    const response = await fetch('/api/flag/remove', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ index })
    });
    gameState = await response.json();
}

async function resetGame() {
    const response = await fetch('/api/reset', {
        method: 'POST'
    });
    gameState = await response.json();
}

async function gameTick() {
    const response = await fetch('/api/tick', {
        method: 'POST'
    });
    gameState = await response.json();
}

async function toggleDebug() {
    const response = await fetch('/api/debug', {
        method: 'POST'
    });
    gameState = await response.json();
    updateDebugButton();
}

function updateDebugButton() {
    if (gameState.debug_mode) {
        debugBtn.classList.add('active');
        debugBtn.textContent = 'Debug: ON';
    } else {
        debugBtn.classList.remove('active');
        debugBtn.textContent = 'Debug Mode';
    }
}

// Event listeners
canvas.addEventListener('mousedown', async (e) => {
    if (e.button === 2) return; // Right click handled separately

    const rect = canvas.getBoundingClientRect();
    const canvasX = e.clientX - rect.left;
    const canvasY = e.clientY - rect.top;
    const { x, y } = canvasToGame(canvasX, canvasY);

    const flagIndex = findFlagAt(x, y);
    if (flagIndex >= 0) {
        draggingFlag = flagIndex;
    } else {
        await placeFlag(x, y);
    }
});

canvas.addEventListener('mousemove', async (e) => {
    const rect = canvas.getBoundingClientRect();
    const canvasX = e.clientX - rect.left;
    const canvasY = e.clientY - rect.top;
    const { x, y } = canvasToGame(canvasX, canvasY);

    mousePos = { x, y };

    if (draggingFlag !== null) {
        await updateFlagPosition(draggingFlag, x, y);
    }
});

canvas.addEventListener('mouseup', () => {
    draggingFlag = null;
});

canvas.addEventListener('mouseleave', () => {
    draggingFlag = null;
});

canvas.addEventListener('contextmenu', async (e) => {
    e.preventDefault();

    const rect = canvas.getBoundingClientRect();
    const canvasX = e.clientX - rect.left;
    const canvasY = e.clientY - rect.top;
    const { x, y } = canvasToGame(canvasX, canvasY);

    const flagIndex = findFlagAt(x, y);
    if (flagIndex >= 0) {
        await removeFlag(flagIndex);
    }
});

resetBtn.addEventListener('click', async () => {
    await resetGame();
});

debugBtn.addEventListener('click', async () => {
    await toggleDebug();
});

// Game loop - tick every 50ms for focus point movement
setInterval(gameTick, 50);

// Initialize
async function init() {
    initCampground();
    await fetchState();
    render();
}

init();
