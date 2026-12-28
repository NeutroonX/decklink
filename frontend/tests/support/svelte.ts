import { plugin } from 'bun';
import { compileModule } from 'svelte/compiler';

// Runes mean nothing to Bun, so modules that use them go through Svelte's compiler, as in a build.
plugin({
  name: 'svelte modules',
  setup(build) {
    const typescript = new Bun.Transpiler({ loader: 'ts' });
    build.onLoad({ filter: /\.svelte\.ts$/ }, async ({ path }) => {
      const source = typescript.transformSync(await Bun.file(path).text());
      const { js } = compileModule(source, { filename: path, generate: 'client' });
      return { contents: js.code, loader: 'js' };
    });
  },
});
