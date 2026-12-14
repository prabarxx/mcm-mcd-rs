# MCM y MCD — Calculadora paso a paso para Android (Rust + Slint)

Aplicación nativa para Android escrita en **Rust** con interfaz declarativa en **Slint** (acelerada por GPU con Skia), diseñada para calcular el **Mínimo Común Múltiplo (MCM)** y el **Máximo Común Divisor (MCD)** de 2 a 6 enteros positivos con explicación detallada paso a paso.

La compilación del APK está 100% automatizada mediante **GitHub Actions** usando `cargo-apk2` (sin necesidad de compilar nada en local).

## Características

- **3 métodos paso a paso completos**:
  1. **Tabla de descomposición simultánea en factores primos**: tabla clásica con barra vertical que distingue visualmente los primos que dividen a todos los números (verde, cuentan para **MCD y MCM**) frente a los que dividen solo a algunos (índigo, solo para **MCM**), con explicación en cada fila.
  2. **Factorización canónica individual**: descompone cada número en potencias de primos (ej. `24 = 2³ × 3`), compara exponentes primo por primo y aplica la regla de oro (menores exponentes comunes para el MCD; mayores exponentes totales para el MCM).
  3. **Algoritmo de Euclides (divisiones sucesivas)**: muestra cada división `Dividendo = Divisor × Cociente + Residuo` hasta llegar a residuo `0` (encadenando etapas automáticamente para 3 o más números) e incluye la relación `MCM(a, b) = (a × b) ÷ MCD(a, b)` y su verificación.
- **Rápida y ligera**: motor matemático en Rust (`u128` con protección contra desbordamiento y factorización con rueda `6k ± 1`), soporte para enteros de hasta 12 dígitos y detección automática de números **PESI** (Primos Entre Sí).
- **Interfaz móvil moderna**: tema oscuro y claro intercambiable, teclado numérico táctil integrado (sin depender del teclado del sistema), ejemplos de un toque y soporte nativo para `safe-area-insets` (notch y barra de gestos).

## Cómo descargar e instalar el APK

1. Ve a la pestaña **Releases** del repositorio (o a **Actions -> Build Android APK -> última ejecución en verde -> Artifacts**).
2. Descarga el archivo `mcm-mcd-arm64-v8a.apk` (compatible con dispositivos Android 8.0+ de 64 bits / `arm64-v8a`).
3. Ábrelo en tu Android y permite la instalación de aplicaciones de orígenes desconocidos si el sistema lo solicita.

## Compilación automática en GitHub Actions

El workflow [`.github/workflows/build-android.yml`](.github/workflows/build-android.yml) se ejecuta en cada `push` a `main`, creación de tags `v*`, `pull_request` o disparo manual (`workflow_dispatch`):

1. **`test`**: ejecuta la suite de pruebas unitarias del motor matemático (`cargo test --lib`).
2. **`build-apk`**: instala JDK 21, Rust + `aarch64-linux-android`, Android API 36, NDK r30 (`30.0.16248370`) y `cargo-apk2`, compila en modo `--release`, firma el APK y lo sube como artefacto (y como activo de Release en tags `v*`).

### Firma persistente del APK (opcional)

El workflow usa los secretos de GitHub Actions `ANDROID_KEYSTORE_BASE64` y `ANDROID_KEYSTORE_PASSWORD` para firmar siempre con el mismo certificado (permitiendo actualizar la app sin desinstalarla). Si el repositorio se bifurca sin esos secretos, genera automáticamente un keystore de firma en el runner para que el APK siga siendo instalable.

## Estructura del proyecto

```text
mcm-mcd-rs/
├── .github/workflows/build-android.yml  # CI/CD: tests + compilación y firma del APK
├── android/res/mipmap-*/ic_launcher.png # Ícono adaptativo en todas las densidades
├── src/
│   ├── lib.rs                           # Controlador Slint + punto de entrada android_main
│   └── math.rs                          # Motor MCM/MCD, tabla simultánea, primos y Euclides + tests
├── ui/
│   ├── app.slint                        # Interfaz móvil declarativa (tema oscuro/claro + teclado)
│   └── fonts/                           # Fuentes Noto Sans y DejaVu Sans Mono embebidas
├── build.rs                             # Compila ui/app.slint con slint-build
└── Cargo.toml                           # Dependencias y metadatos Android para cargo-apk2
```
