"""Reproducible generated test PDFs; requires ReportLab only when regenerating."""
from pathlib import Path
from reportlab.pdfgen import canvas

ROOT = Path(__file__).resolve().parents[2] / "tests" / "fixtures"
ROOT.mkdir(parents=True, exist_ok=True)
for name, pages in [("figure.pdf", 1), ("multipage.pdf", 2)]:
    doc = canvas.Canvas(str(ROOT / name), pagesize=(200, 360), invariant=1)
    for page in range(pages):
        doc.setFont("Helvetica", 12)
        doc.drawString(20, 330, "Portrait PDF figure" if page == 0 else "Page 2 - reject this PDF")
        doc.setStrokeColorRGB(0.15, 0.2, 0.22)
        doc.line(25, 55, 175, 55)
        doc.line(25, 55, 25, 300)
        doc.setStrokeColorRGB(0.2, 0.5, 0.85)
        doc.setLineWidth(3)
        path = doc.beginPath()
        path.moveTo(30, 70)
        for x, y in [(55, 105), (80, 100), (105, 175), (130, 210), (165, 275)]:
            path.lineTo(x, y)
        doc.drawPath(path)
        doc.setFont("Helvetica", 10)
        doc.drawString(70, 28, "Time (s)")
        doc.drawString(35, 305, "Response")
        doc.showPage()
    doc.save()
