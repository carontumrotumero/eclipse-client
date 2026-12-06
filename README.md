# Eclipse Client

Launcher propio de **Eclipse Studio** para administrar instancias de Minecraft,
con panel web de administración y backend en Rust. Ver el documento de
especificación original para el detalle completo de requisitos.

Estética: oscura, neón naranja→rosa→violeta sobre paneles redondeados
(inspirada en las referencias del spec, tipo GTA VI).

## Estructura del repo

```
eclipse-client/
├── launcher/   # App de escritorio (Tauri 2 + React + TypeScript), Windows/macOS/Linux
├── backend/    # API (Rust + axum + SQLite), cuentas/instancias/noticias/EAC
└── panel/      # Panel web de administración (React + TypeScript)
```

## Estado actual (esqueleto full-stack)

Ya funcional de punta a punta:

- **Launcher**: UI completa (Inicio con noticias, Instancias, Skins,
  Configuración) + lógica Rust real de descarga con verificación SHA-256,
  reintentos, detección de Java multiplataforma y lanzamiento de proceso
  detached. Datos de instancias se leen de `instances.json` local (seed
  incluido) — falta conectarlo al backend (`manifest_url` por instancia).
- **Backend**: API REST con SQLite, cuentas no-premium (registro/login con
  Argon2 + JWT), instancias, noticias, manifiestos, y endpoints de EAC.
  Login premium (Microsoft/Mojang) queda **sin implementar a propósito**:
  requiere credenciales OAuth de Azure que no están configuradas acá.
- **Panel**: login de administrador, dashboard, CRUD de instancias y
  noticias, listado/revisión de alertas EAC.

## Por hacer (ver `Eclipse_Client_Especificacion.txt` del owner para el detalle)

- Resolución real de versión de Minecraft/loader y generación de
  `launch.json` por instancia (hoy el lanzamiento requiere que ese archivo
  ya exista).
- Conectar `manifest_url` de cada instancia del launcher al backend.
- Login premium real (requiere app registrada en Azure/Microsoft).
- Sistema de skins conectado a cuenta.
- EAC: lado cliente (detección real de archivos/mods no autorizados) — hoy
  solo existe el endpoint que recibe alertas.
- Gestión de archivos del panel (SFTP, subida/extracción de ZIP con
  protección contra path traversal).
- Firma/autenticación de manifiestos.
- Licencia del proyecto (sin definir todavía) y revisión de licencias de
  dependencias de terceros.

## Desarrollo

### Launcher

```bash
cd launcher
npm install
npm run tauri dev
```

### Backend

```bash
cd backend
cp .env.example .env
# generar hash para ADMIN_PASSWORD_HASH:
cargo run --bin hash_password -- "tu-contrasena"
# pegar el hash en .env, luego:
cargo run
```

### Panel

```bash
cd panel
npm install
cp .env.example .env
npm run dev
```

## Stack

- **Launcher**: Tauri 2, React 19, TypeScript, Tailwind CSS v4, Framer Motion,
  Lucide, Zustand.
- **Backend**: Rust, Axum, SQLx (SQLite), Argon2, JWT (`jsonwebtoken`),
  Reqwest.
- **Panel**: React 19, TypeScript, Tailwind CSS v4, React Router, Zustand.
