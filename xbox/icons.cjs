const sharp = require('../node_modules/sharp'); const fs = require('fs'); const out = process.argv[2];
const inner = fs.readFileSync(__dirname + '/../public/branding/mark.svg', 'utf8').replace(/^<svg[^>]*>|<\/svg>$/g, '');
(async () => { for (const [n, w, h, k] of [['Square150', 150, 150, .62], ['Square310', 310, 310, .62], ['Square44', 44, 44, .92], ['Store', 50, 50, .9], ['Wide', 310, 150, .3], ['Splash', 620, 300, .22]]) {
  const s = w * k; await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><rect width="${w}" height="${h}" fill="#08090D"/><svg x="${(w - s) / 2}" y="${(h - s) / 2}" width="${s}" height="${s}" viewBox="0 0 64 64">${inner}</svg></svg>`)).png().toFile(`${out}/${n}.png`); } })();
