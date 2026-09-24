# ws3kp (vendored)

Static front end of [netbymatt/ws3kp](https://github.com/netbymatt/ws3kp) (WeatherStar 3000+),
MIT licensed (see LICENSE). This is its `server/` folder as-is, minus the SCSS sources, plus
`index.html` rendered once from `views/index.ejs` (production: false), with one small `<style>`
block added after `main.css` that centers the scaled screen in kiosk mode (marked `tuner:`). tuner serves the folder to
WebView2 through a virtual host, so no Node server is needed; the page talks to api.weather.gov
directly.

To refresh: clone ws3kp, `npm install --omit=dev`, render `views/index.ejs` with ejs
(`{ production: false, version }`) to `index.html`, re-add the `tuner:` style block, and copy
`server/` over this folder.
