import type { Instance, NewsItem, AccountSummary } from "./types";

export const mockAccount: AccountSummary = {
  id: "acc_1",
  username: "Rotumero",
  kind: "non_premium",
};

export const mockInstances: Instance[] = [
  {
    id: "inst_eclipsesafio4",
    slug: "eclipsesafio-4",
    name: "EclipseSafio 4",
    tagline: "Una nueva era de supervivencia comienza",
    description:
      "Lleno de peligros, donde cada decision cuenta y un error puede cambiarlo todo. Solo los mas fuertes lograran llegar al final.",
    logoUrl: "",
    backgroundUrl: "",
    minecraftVersion: "1.20.1",
    loader: { kind: "forge", version: "47.3.0" },
    modpackVersion: "4.0.0",
    modCount: 212,
    javaVersion: 17,
    recommendedMemoryMb: 6144,
    downloadSizeBytes: 3.4 * 1024 * 1024 * 1024,
    status: "suspended",
    availability: "suspended",
    favorite: true,
  },
  {
    id: "inst_pedsafio4",
    slug: "pedsafio-4",
    name: "PEDSafio 4",
    tagline: "El estreno ya esta en marcha",
    description:
      "Fabric puro, desafio renovado. Descarga ligera, mods cuidadosamente seleccionados para una experiencia fresca.",
    logoUrl: "",
    backgroundUrl: "",
    minecraftVersion: "1.21.1",
    loader: { kind: "fabric", version: "0.16.9" },
    modpackVersion: "1.0.121",
    modCount: 45,
    javaVersion: 21,
    recommendedMemoryMb: 4096,
    downloadSizeBytes: 0.6 * 1024 * 1024 * 1024,
    status: "update_available",
    availability: "active",
  },
  {
    id: "inst_vanillaplus",
    slug: "vanilla-plus",
    name: "Vanilla+",
    tagline: "Minecraft como deberia ser, pulido",
    description: "Ligeras mejoras de calidad de vida sin romper la experiencia original.",
    logoUrl: "",
    backgroundUrl: "",
    minecraftVersion: "1.21.1",
    loader: { kind: "fabric", version: "0.16.9" },
    modpackVersion: "2.3.0",
    modCount: 18,
    javaVersion: 21,
    recommendedMemoryMb: 3072,
    downloadSizeBytes: 0.2 * 1024 * 1024 * 1024,
    status: "up_to_date",
    availability: "active",
  },
];

export const mockNews: NewsItem[] = [
  {
    id: "news_1",
    title: "PEDSAFIO 4 se estrena el domingo 6 de diciembre",
    excerpt:
      "Inicio aproximado 3:00 PM (hora Peru). Ya podes ir descargando o actualizando el modpack, aunque no es lo mas recomendable: puede cambiar antes del estreno.",
    instanceId: "inst_pedsafio4",
    publishedAt: new Date().toISOString(),
    featured: true,
  },
  {
    id: "news_2",
    title: "Mantenimiento programado del EAC",
    excerpt: "Revision de manifiestos y hashes en todas las instancias activas.",
    publishedAt: new Date(Date.now() - 86400000).toISOString(),
  },
  {
    id: "news_3",
    title: "EclipseSafio 4 suspendida temporalmente",
    excerpt: "El plan del studio no incluye esta instancia por ahora.",
    instanceId: "inst_eclipsesafio4",
    publishedAt: new Date(Date.now() - 2 * 86400000).toISOString(),
  },
];
