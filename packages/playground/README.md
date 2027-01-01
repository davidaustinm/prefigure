# PreFigure Playground

An in-browser playground for PreFigure.

## Data files

The **Data Files** button adds files for a diagram to use: a table for `<read>` or
a picture for `<image>`, by the name each file has on your computer. They are kept
in the page's memory, so they never leave the browser and are gone on a reload, and
a share link doesn't carry them. Every engine gets the same files: the Rust ones ask
`PrefigBrowserApi.readFile`, and Python finds them in Pyodide's file system.

## Publication file

The **Publication File** tab edits the `pf_publication.xml` that a PreFigure project
applies to all its diagrams: default attributes, palettes, styles and TeX macros. It
starts as the template that `prefig new` copies into a project, and a share link
carries it if it has been changed. The engines get its text as an argument
of `build_from_string`, and hand its macros to `PrefigBrowserApi.addMacros`. RaTeX
has no macros, so that engine warns instead. `<directories>` has no effect here,
since data files are found by name alone.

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
