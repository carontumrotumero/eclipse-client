use crate::models::{Availability, InstanceMeta, InstanceStatus, Loader, LoaderKind};

/// First-run defaults so the launcher is browsable before any instance has
/// ever been installed or synced from the admin backend.
pub fn default_instances() -> Vec<InstanceMeta> {
    vec![
        InstanceMeta {
            id: "inst_eclipsesafio4".into(),
            slug: "eclipsesafio-4".into(),
            name: "EclipseSafio 4".into(),
            tagline: "Una nueva era de supervivencia comienza".into(),
            description: "Lleno de peligros, donde cada decision cuenta.".into(),
            logo_url: String::new(),
            background_url: String::new(),
            minecraft_version: "1.20.1".into(),
            loader: Loader { kind: LoaderKind::Forge, version: "47.3.0".into() },
            modpack_version: "4.0.0".into(),
            mod_count: Some(212),
            java_version: 17,
            recommended_memory_mb: 6144,
            download_size_bytes: 3_650_000_000,
            status: InstanceStatus::Suspended,
            availability: Availability::Suspended,
            manifest_url: None,
        },
        InstanceMeta {
            id: "inst_pedsafio4".into(),
            slug: "pedsafio-4".into(),
            name: "PEDSafio 4".into(),
            tagline: "El estreno ya esta en marcha".into(),
            description: "Fabric puro, desafio renovado.".into(),
            logo_url: String::new(),
            background_url: String::new(),
            minecraft_version: "1.21.1".into(),
            loader: Loader { kind: LoaderKind::Fabric, version: "0.16.9".into() },
            modpack_version: "1.0.121".into(),
            mod_count: Some(45),
            java_version: 21,
            recommended_memory_mb: 4096,
            download_size_bytes: 650_000_000,
            status: InstanceStatus::NotInstalled,
            availability: Availability::Active,
            manifest_url: None,
        },
    ]
}
