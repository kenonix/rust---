// =============================================================================
// ⚡ Tauri 프론트엔드 JavaScript (app.js) - 매끄러운 곡선 파형 & 멀티미디어
// =============================================================================

let count = 0;
let animationTime = 0;

// DOM 요소 획득
const nameInput = document.getElementById('nameInput');
const ageSlider = document.getElementById('ageSlider');
const ageValue = document.getElementById('ageValue');
const counterDisplay = document.getElementById('counterDisplay');

const freqSlider = document.getElementById('freqSlider');
const freqValue = document.getElementById('freqValue');
const volSlider = document.getElementById('volSlider');
const volValue = document.getElementById('volValue');

const msgGreeting = document.getElementById('msgGreeting');
const msgCounter = document.getElementById('msgCounter');
const msgAudioInfo = document.getElementById('msgAudioInfo');
const msgRustReply = document.getElementById('msgRustReply');

// -----------------------------------------------------------------------------
// 1. [정적 매끄러운 삼각함수 곡선 (Static Smooth Curve)]
// -----------------------------------------------------------------------------
function drawStaticGraph() {
    const canvas = document.getElementById('staticCanvas');
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const width = canvas.width;
    const height = canvas.height;

    ctx.fillStyle = '#090d16';
    ctx.fillRect(0, 0, width, height);

    ctx.strokeStyle = '#1e293b';
    ctx.lineWidth = 1;
    for (let x = 0; x < width; x += 30) {
        ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, height); ctx.stroke();
    }
    for (let y = 0; y < height; y += 25) {
        ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(width, y); ctx.stroke();
    }

    // 부드러운 Bezier 곡선 렌더링
    ctx.strokeStyle = '#6366f1';
    ctx.lineWidth = 3;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.shadowColor = '#6366f1';
    ctx.shadowBlur = 8;
    ctx.beginPath();

    const centerY = height / 2;
    const numPoints = 120;
    const points = [];
    for (let i = 0; i < numPoints; i++) {
        const t = i / (numPoints - 1);
        const x = t * width;
        const y = centerY + Math.sin(t * Math.PI * 6) * Math.cos(t * Math.PI * 3) * (height * 0.35);
        points.push({ x, y });
    }

    ctx.moveTo(points[0].x, points[0].y);
    for (let i = 1; i < points.length - 1; i++) {
        const xc = (points[i].x + points[i + 1].x) / 2;
        const yc = (points[i].y + points[i + 1].y) / 2;
        ctx.quadraticCurveTo(points[i].x, points[i].y, xc, yc);
    }
    ctx.stroke();
    ctx.shadowBlur = 0;
}

// -----------------------------------------------------------------------------
// 2. [60 FPS 실시간 첨점 없는 부드러운 오디오 파형 (Smooth Animated Waveform)]
// -----------------------------------------------------------------------------
function animateAudioWaveform() {
    const canvas = document.getElementById('audioCanvas');
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    const width = canvas.width;
    const height = canvas.height;

    const freq = parseFloat(freqSlider.value);
    const vol = parseFloat(volSlider.value);

    animationTime += 0.03;

    ctx.fillStyle = '#050811';
    ctx.fillRect(0, 0, width, height);

    ctx.strokeStyle = '#111827';
    ctx.lineWidth = 1;
    for (let x = 0; x < width; x += 40) {
        ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, height); ctx.stroke();
    }

    // 1) 스펙트럼 이퀄라이저 바
    const numBars = 32;
    const barWidth = (width - 20) / numBars;
    for (let i = 0; i < numBars; i++) {
        const t = i / numBars;
        const hFactor = (Math.abs(Math.sin(t * freq * 6 + animationTime * 4)) * 0.6 +
                        Math.abs(Math.cos(t * 10 - animationTime * 6)) * 0.4) * vol;
        const barH = hFactor * (height * 0.6);
        const x = 10 + i * barWidth;
        const y = height - 10 - barH;

        const gradient = ctx.createLinearGradient(0, height - 10, 0, y);
        gradient.addColorStop(0, '#6366f1');
        gradient.addColorStop(0.5, '#10b981');
        gradient.addColorStop(1, '#ec4899');

        ctx.fillStyle = gradient;
        ctx.fillRect(x + 1, y, barWidth - 2, barH);
    }

    // 2) 💡 [60 FPS 첨점 없는 100% 매끄러운 2차 베지어 곡선 (Quadratic Curve Spline)]
    const centerY = height / 2;
    ctx.strokeStyle = '#38bdf8';
    ctx.lineWidth = 3.5;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.shadowColor = '#38bdf8';
    ctx.shadowBlur = 10;
    ctx.beginPath();

    const numPoints = 80;
    const points = [];
    for (let i = 0; i < numPoints; i++) {
        const t = i / (numPoints - 1);
        const x = t * width;
        const w1 = Math.sin(t * freq * 10 - animationTime * 5);
        const w2 = Math.cos(t * freq * 20 + animationTime * 8) * 0.3;
        const y = centerY + (w1 + w2) * (height * 0.3) * vol;
        points.push({ x, y });
    }

    ctx.moveTo(points[0].x, points[0].y);
    for (let i = 1; i < points.length - 1; i++) {
        const xc = (points[i].x + points[i + 1].x) / 2;
        const yc = (points[i].y + points[i + 1].y) / 2;
        ctx.quadraticCurveTo(points[i].x, points[i].y, xc, yc);
    }
    ctx.stroke();
    ctx.shadowBlur = 0;

    requestAnimationFrame(animateAudioWaveform);
}

// -----------------------------------------------------------------------------
// 3. [사진 1개로 다양한 크기 & 영역 잘라내기 렌더링 (Image Crop & Sizing)]
// -----------------------------------------------------------------------------
function generateAndDrawImageCrops() {
    const offscreen = document.createElement('canvas');
    offscreen.width = 256;
    offscreen.height = 256;
    const octx = offscreen.getContext('2d');

    const grad = octx.createRadialGradient(128, 128, 10, 128, 128, 140);
    grad.addColorStop(0, '#ec4899');
    grad.addColorStop(0.5, '#6366f1');
    grad.addColorStop(1, '#10b981');
    octx.fillStyle = grad;
    octx.fillRect(0, 0, 256, 256);

    octx.strokeStyle = 'rgba(255, 255, 255, 0.4)';
    octx.lineWidth = 3;
    for (let r = 20; r <= 100; r += 25) {
        octx.beginPath(); octx.arc(128, 128, r, 0, Math.PI * 2); octx.stroke();
    }
    octx.fillStyle = '#ffffff';
    octx.font = 'bold 24px sans-serif';
    octx.fillText('RUST', 85, 136);

    const cFull = document.getElementById('cropCanvasFull').getContext('2d');
    cFull.drawImage(offscreen, 0, 0, 256, 256, 0, 0, 100, 100);

    const cCenter = document.getElementById('cropCanvasCenter').getContext('2d');
    cCenter.drawImage(offscreen, 64, 64, 128, 128, 0, 0, 100, 100);

    const cTopLeft = document.getElementById('cropCanvasTopLeft').getContext('2d');
    cTopLeft.drawImage(offscreen, 0, 0, 128, 128, 0, 0, 100, 100);

    const cBottomRight = document.getElementById('cropCanvasBottomRight').getContext('2d');
    cBottomRight.drawImage(offscreen, 128, 128, 128, 128, 0, 0, 100, 100);

    const cCircle = document.getElementById('cropCanvasCircle').getContext('2d');
    cCircle.drawImage(offscreen, 64, 64, 128, 128, 0, 0, 100, 100);

    const cWide = document.getElementById('cropCanvasWide').getContext('2d');
    cWide.drawImage(offscreen, 0, 80, 256, 96, 0, 0, 210, 60);
}

// -----------------------------------------------------------------------------
// 4. [Tauri Rust IPC 통신 및 UI 업데이트]
// -----------------------------------------------------------------------------
function updateUI() {
    const name = nameInput.value || '익명';
    const age = ageSlider.value;
    const freq = freqSlider.value;
    const vol = Math.round(volSlider.value * 100);

    ageValue.textContent = age;
    counterDisplay.textContent = count;
    freqValue.textContent = freq;
    volValue.textContent = vol;

    msgGreeting.textContent = `👋 안녕하세요, ${name} 님! (${age}세)`;
    msgCounter.textContent = `🔢 카운터 상태: ${count}`;
    msgAudioInfo.textContent = `🎵 오디오 설정: 주파수 ${freq}Hz, 볼륨 ${vol}%`;

    callRustBackend(name, count);
}

async function callRustBackend(name, currentCount) {
    if (window.__TAURI__ && window.__TAURI__.invoke) {
        try {
            const reply = await window.__TAURI__.invoke('greet', { 
                name: name,
                count: currentCount 
            });
            msgRustReply.textContent = `🦀 Rust IPC 응답: ${reply}`;
        } catch (err) {
            console.error("Tauri Invoke Error:", err);
            msgRustReply.textContent = `🦀 Rust 연동 상태: 오류 발생 (${err})`;
        }
    } else {
        msgRustReply.textContent = `🦀 Rust IPC: 일반 웹 브라우저 미리보기 모드`;
    }
}

nameInput.addEventListener('input', updateUI);
ageSlider.addEventListener('input', updateUI);
freqSlider.addEventListener('input', updateUI);
volSlider.addEventListener('input', updateUI);

btnPlus.addEventListener('click', () => { count++; updateUI(); });
btnMinus.addEventListener('click', () => { count--; updateUI(); });
btnReset.addEventListener('click', () => { count = 0; updateUI(); });

window.addEventListener('DOMContentLoaded', () => {
    drawStaticGraph();
    generateAndDrawImageCrops();
    animateAudioWaveform();
    updateUI();
});
