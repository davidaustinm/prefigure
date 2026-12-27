# PreFigure Playground

An in-browser playground for PreFigure.

## Data files

The **Data Files** button adds files for a diagram to use: a table for `<read>` or
a picture for `<image>`, by the name each file has on your computer. They are kept
in the page's memory, so they never leave the browser and are gone on a reload, and
a share link doesn't carry them. Every engine gets the same files: the Rust ones ask
`PrefigBrowserApi.readFile`, and Python finds them in Pyodide's file system.

## Building

Before building, you must run `poetry build` in the root `prefigure/` directory in order
to create a `.whl` file (a wheel). This file is dynamically copied when building the playground
so that the playground always uses the development version of PreFigure.

After a prefigure wheel has been built, run

```
npm install
npm run build
```

or, to start in development mode

```
npm install
npm run dev
```
