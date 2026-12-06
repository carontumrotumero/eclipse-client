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
  **Resolución real de versión** (`prepare_launch`): dado `minecraft_version`
  + `loader` de una instancia, resuelve el perfil oficial de Mojang
  (manifiesto → version json, con reglas de SO aplicadas) y lo fusiona con
  el perfil de Fabric cuando corresponde, descarga client jar + librerías +
  assets a una cache compartida por versión, y escribe `launch.json` con
  clases/classpath/argumentos ya resueltos. `launch_instance` sustituye los
  placeholders (`${auth_player_name}`, `${classpath}`, etc.) con una cuenta
  offline/no-premium y lanza el proceso real de Java.
  Verificado en vivo contra la API real de Mojang (1.21.1 vanilla: manifest
  → version json → descarga de `client.jar` real). La ruta Fabric sigue el
  mismo esquema documentado pero no se pudo verificar en vivo en esta
  sesión porque `meta.fabricmc.net` no respondía desde esta red — revisar
  apenas se pruebe en una maquina real.
  **Forge**: soportado corriendo el instalador oficial en modo headless
  (`java -jar forge-installer.jar --installClient <cache>`), apuntado a la
  misma cache compartida de librerias/versiones — el instalador hace el
  binpatching/merge real, nosotros solo leemos el `version.json` que deja y
  reusamos el mismo pipeline de librerias/assets. Compila limpio pero **no
  se pudo probar en vivo en esta sesión**: el entorno de esta sesión de
  Claude Code bloquea ejecutar archivos descargados (asi sea el instalador
  oficial de Forge), asi que falta validar `prepare_launch` con Forge en una
  maquina real antes de confiar en el para producción.
  **NeoForge/Quilt: todavía no soportados** (error explícito, no se finge
  que funciona).
- **Backend**: API REST con SQLite, cuentas no-premium (registro/login con
  Argon2 + JWT), instancias, noticias, manifiestos, y endpoints de EAC.
  Login premium (Microsoft/Mojang) queda **sin implementar a propósito**:
  requiere credenciales OAuth de Azure que no están configuradas acá.
- **Panel**: login de administrador, dashboard, CRUD de instancias y
  noticias, listado/revisión de alertas EAC.

## Por hacer (ver `Eclipse_Client_Especificacion.txt` del owner para el detalle)

- Probar el flujo de Forge en una maquina real (no se pudo ejecutar el
  instalador en esta sesión por restricciones del entorno) y agregar
  soporte de NeoForge/Quilt.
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
