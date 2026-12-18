import QtQuick
import "../theme"
import "../services"

Canvas {
    id: root

    property var values: []
    property real minVal: 0
    property real maxVal: 100
    property color strokeColor: Palette.accent
    property bool active: true

    onValuesChanged: if (visible && active && !ShellState.cullEffects) requestPaint()
    onStrokeColorChanged: if (visible) requestPaint()
    onVisibleChanged: if (visible) requestPaint()

    onPaint: {
        const ctx = getContext("2d");
        ctx.clearRect(0, 0, width, height);
        if (!values || values.length < 2 || width <= 4 || height <= 4) return;

        const span = Math.max(1, maxVal - minVal);
        const stepX = width / (values.length - 1);

        ctx.beginPath();
        for (let i = 0; i < values.length; i++) {
            const x = i * stepX;
            const norm = Math.max(0, Math.min(1, (values[i] - minVal) / span));
            const y = height - 3 - norm * (height - 6);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
        }
        ctx.lineTo(width, height);
        ctx.lineTo(0, height);
        ctx.closePath();

        const grad = ctx.createLinearGradient(0, 0, 0, height);
        grad.addColorStop(0.0, Qt.rgba(strokeColor.r, strokeColor.g, strokeColor.b, 0.28));
        grad.addColorStop(1.0, Qt.rgba(strokeColor.r, strokeColor.g, strokeColor.b, 0.0));
        ctx.fillStyle = grad;
        ctx.fill();

        ctx.beginPath();
        for (let i = 0; i < values.length; i++) {
            const x = i * stepX;
            const norm = Math.max(0, Math.min(1, (values[i] - minVal) / span));
            const y = height - 3 - norm * (height - 6);
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
        }
        ctx.strokeStyle = strokeColor;
        ctx.lineWidth = 1.75;
        ctx.lineJoin = "round";
        ctx.stroke();
    }
}
