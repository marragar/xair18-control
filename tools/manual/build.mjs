// Genera las capturas y los videos del manual.
//   node build.mjs            todo
//   node build.mjs --images   solo capturas
//   node build.mjs 01         solo los temas que empiezan asi
import { readdirSync } from "node:fs";
import { openStudio } from "./studio.mjs";

const args = process.argv.slice(2);
const imagesOnly = args.includes("--images");
const wanted = args.filter((a) => !a.startsWith("--"));
const names = readdirSync(new URL("./topics/", import.meta.url))
  .filter((name) => name.endsWith(".mjs"))
  .filter((name) => !wanted.length || wanted.some((w) => name.startsWith(w)))
  .sort();

const studio = await openStudio();
try {
  for (const name of names) {
    const { default: topic } = await import(`./topics/${name}`);
    await topic.screenshots(studio);
    console.log(`${name}: capturas`);
    if (!imagesOnly) console.log(`${name}: ${await topic.film(studio)}`);
  }
} finally {
  await studio.close();
}
if (studio.problems.length) {
  console.error([...new Set(studio.problems)].join("\n"));
  process.exitCode = 1;
}
