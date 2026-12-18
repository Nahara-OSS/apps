public fn lab2lch(lab: vec3f) -> vec3f {
    return vec3f(lab.x, length(lab.yz), atan2(lab.z, lab.y));
}

public fn lch2lab(lch: vec3f) -> vec3f {
    return vec3f(lch.x, lch.y * cos(lch.z), lch.y * sin(lch.z));
}

const LAB_L_E = 216.0 / 24389.0;
const LAB_L_K = 24389.0 / 27.0;

public fn xyz2lab(xyz: vec3f, wp: vec3f) -> vec3f {
    let r = xyz / wp;
    let f = select(
        (LAB_L_K * r + 16.0) / 116.0,
        sign(r) * pow(abs(r), vec3f(1.0 / 3.0)),
        r > vec3f(LAB_L_E),
    );
    return vec3f(116.0 * f.y - 16.0, 500.0 * (f.x - f.y), 200.0 * (f.y - f.z));
}

public fn lab2xyz(lab: vec3f, wp: vec3f) -> vec3f {
    let fy = (lab.x + 16.0) / 116.0;
    let f = vec3(fy + (lab.y / 500.0), fy, fy - (lab.z / 200.0));
    let f3 = f * f * f;
    let r = select(
        // during select(), we use xzy order here
        vec3f((116.0 * f.xz - 16.0) / LAB_L_K, lab.x / LAB_L_K),
        f3.xzy,
        vec3(f3.xz > vec2(LAB_L_E), lab.x > LAB_L_K * LAB_L_E),
    ).xzy; // <-- restore back to xyz
    return r * wp;
}

public fn hue2rgb(hue: f32) -> vec3f {
    let h = hue * 6.0;
    return clamp(
        vec3(abs(h - 3.0) - 1.0, 2.0 - abs(h - 2.0), 2.0 - abs(h - 4.0)),
        vec3(0.0),
        vec3(1.0),
    );
}

public fn hsv2rgb(hsv: vec3f) -> vec3f {
    return mix(vec3(1.0), hue2rgb(hsv.x), hsv.y) * hsv.z;
}

public fn hsl2rgb(hsl: vec3f) -> vec3f {
    return (hue2rgb(hsl.x) - 0.5) * hsl.y * (1.0 - abs(hsl.z * 2.0 - 1.0)) + hsl.z;
}
