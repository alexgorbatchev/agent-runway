import tailwind from "bun-plugin-tailwind";

const result = await Bun.build({
  entrypoints: ["src/main.tsx"],
  outdir: "dist/assets",
  target: "browser",
  minify: true,
  reactCompiler: true,
  plugins: [tailwind],
  loader: { ".svg": "dataurl" },
  naming: { entry: "app.[ext]", asset: "app.[ext]" },
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
});
if (!result.success) throw new AggregateError(result.logs, "The dashboard build failed");
await Bun.write("dist/index.html", Bun.file("index.html"));
await Bun.write("dist/assets/favicon.svg", Bun.file("favicon.svg"));
