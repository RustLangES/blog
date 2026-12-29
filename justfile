get-sitemap:
    rm -f assets/sitemap.xml
    wget -S -P assets https://github.com/Phosphorus-M/sitemap-rustico/releases/download/latest/sitemap.xml

setup: get-sitemap
    git submodule update --init --recursive
    pnpm install --ignore-scripts
    cd design-system-components && pnpm install --ignore-scripts
    cd design-system-components/styles && pnpm run build
    cp node_modules/@rustlanges/styles/dist/bundled.css bundled.css
