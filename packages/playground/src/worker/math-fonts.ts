/**
 * The parts of MathJax's font that it loads when a formula first needs them, such
 * as the letters of `\mathbb` and `\mathcal`.
 *
 * MathJax loads them asynchronously, but PreFigure needs each label at once, so
 * they have to be here already. These are the ones for mathematics. The rest are
 * alphabets, such as Cyrillic, and would be several megabytes more.
 */
import { mathjax } from "@mathjax/src/mjs/mathjax.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/accents.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/arrows.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/calligraphic.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/double-struck.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/fraktur.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/math.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/monospace.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/sans-serif.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/script.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/shapes.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/symbols.js";
import "@mathjax/mathjax-newcm-font/js/svg/dynamic/variants.js";

// Importing a part readies it, so when MathJax asks for one there is nothing left
// to do. A character from any other part is drawn in the browser's own font.
mathjax.asyncLoad = () => {};
mathjax.asyncIsSynchronous = true;
