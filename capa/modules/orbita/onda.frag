#version 440
// Visualizador: un rectángulo y 96 valores. Todos los estilos comparten este núcleo.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix; float qt_Opacity;
    mat4 b0; mat4 b1; mat4 b2; mat4 b3; mat4 b4; mat4 b5;
    vec4 c1; vec4 c2; vec2 tam;
    float n; float estilo; float hueco; float redondo; float piso; float origen; float gana; float realce; float fase; float grueso; float amp;
};
float crudo(int i) {
    int k = i / 16, j = i - k * 16, f = j / 4, c = j - f * 4;
    mat4 m = k == 0 ? b0 : k == 1 ? b1 : k == 2 ? b2 : k == 3 ? b3 : k == 4 ? b4 : b5;
    return m[c][f];
}
float val(float i) {
    i = clamp(i, 0.0, n - 1.0);
    float x = i / max(1.0, n - 1.0);
    float r = realce < 0.5 ? 1.0 : realce < 1.5 ? mix(1.6, 0.55, x) : realce < 2.5 ? 0.6 + 1.1 * exp(-pow((x - 0.42) / 0.22, 2.0)) : mix(0.55, 1.9, x);
    return clamp(crudo(int(i)) * gana * r * amp, 0.0, 1.0);
}
float suave(float x) { float i = floor(x), f = x - i; f = f * f * (3.0 - 2.0 * f); return mix(val(i), val(i + 1.0), f); }
float caja(vec2 p, vec2 m, float r) { r = min(r, min(m.x, m.y)); vec2 q = abs(p) - m + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }
float tapa(float d) { return clamp(0.5 - d, 0.0, 1.0); }
void main() {
    vec2 p = qt_TexCoord0 * tam;
    float a = 0.0, g = 0.0;                       // cuánto pinta y dónde va del degradado
    if (estilo < 1.5 || estilo > 6.5) {           // barras, espejo y franja
        float w = tam.x / n, i = floor(p.x / w), b = max(1.0, w * (1.0 - hueco));
        bool medio = (estilo > 0.5 && estilo < 1.5) || origen > 1.5;
        float h = max(piso, val(i) * tam.y);
        float cy = medio ? tam.y * 0.5 : origen > 0.5 ? h * 0.5 : tam.y - h * 0.5;
        a = tapa(caja(p - vec2((i + 0.5) * w, cy), vec2(b * 0.5, h * 0.5), redondo * b * 0.5));
        g = medio ? abs(p.y / tam.y - 0.5) * 2.0 : origen > 0.5 ? p.y / tam.y : 1.0 - p.y / tam.y;
    } else if (estilo < 2.5) {                    // puntos
        float w = tam.x / n, i = floor(p.x / w), filas = max(2.0, floor(tam.y / w)), fh = tam.y / filas;
        float f = floor(p.y / fh), alto = (filas - f - 0.5) / filas, v = val(i);
        float e = clamp((v - alto) * filas + 0.5, 0.0, 1.0);
        float r = w * 0.5 * (1.0 - hueco * 0.6) * mix(0.26, 1.0, e);
        a = tapa(length(p - vec2((i + 0.5) * w, (f + 0.5) * fh)) - r) * mix(0.16, 1.0, e);
        g = alto;
    } else if (estilo < 4.5) {                    // línea y onda rellena
        float x = qt_TexCoord0.x * (n - 1.0), y = tam.y - piso - suave(x) * (tam.y - piso - grueso);
        float dx = 0.5, y2 = tam.y - piso - suave(x + dx) * (tam.y - piso - grueso);
        float pend = (y2 - y) / (dx * tam.x / (n - 1.0));
        float d = abs(p.y - y) / sqrt(1.0 + pend * pend);
        a = tapa(d - grueso * 0.5); g = 1.0 - p.y / tam.y;
        if (estilo > 3.5 && p.y > y) a = max(a, 0.10 + 0.55 * (1.0 - (p.y - y) / max(1.0, tam.y - y)));
    } else {
        vec2 q = p - tam * 0.5; float R = min(tam.x, tam.y) * 0.5, r = length(q);
        if (estilo < 5.5) {                       // anillo
            float an = atan(q.x, -q.y) / 6.2831853 + 0.5, x = abs(an * 2.0 - 1.0) * (n - 1.0), i = floor(x + 0.5);
            float R0 = R * 0.60, paso = 3.14159265 * R0 / (n - 1.0), largo = max(piso, val(i) * (R - R0));
            float off = (x - i) * 3.14159265 * r / (n - 1.0);
            a = tapa(caja(vec2(off, r - R0 - largo * 0.5), vec2(max(0.6, paso * (1.0 - hueco) * 0.5), largo * 0.5), redondo * paso));
            g = (r - R0) / (R - R0);
        } else {                                  // órbita: los graves la hacen latir
            float graves = (val(0.0) + val(1.0) + val(2.0)) / 3.0, medios = val(n * 0.4), agudos = val(n * 0.75);
            for (int k = 0; k < 3; k++) {
                float t = float(k) * 1.0471976, e = k == 0 ? graves : k == 1 ? medios : agudos;
                vec2 s = vec2(cos(t) * q.x + sin(t) * q.y, -sin(t) * q.x + cos(t) * q.y);
                vec2 ab = vec2(R * (0.80 + 0.12 * e), R * (0.30 + 0.16 * e));
                float l = length(s / ab), d = abs(l - 1.0) * l / max(length(s / (ab * ab)), 0.00001);
                a = max(a, tapa(d - grueso * 0.35) * (0.35 + 0.5 * e));
                float f = fase * (0.7 + 0.35 * float(k)) + float(k) * 2.1;
                a = max(a, tapa(length(s - ab * vec2(cos(f), sin(f))) - R * (0.030 + 0.045 * e)));
            }
            float nuc = R * (0.13 + 0.10 * graves);
            a = max(a, tapa(r - nuc)); a = max(a, 0.28 * graves * exp(-max(0.0, r - nuc) / (R * 0.16)));
            g = r / R;
        }
    }
    vec4 c = mix(c1, c2, clamp(g, 0.0, 1.0));
    fragColor = vec4(c.rgb * c.a, c.a) * a * qt_Opacity;
}
