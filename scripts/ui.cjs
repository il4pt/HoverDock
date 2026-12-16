require('esbuild').buildSync({
 entryPoints:['ui/main.tsx'],bundle:true,jsx:'automatic',target:'chrome120',
 outfile:'src/renderer/elements.js',minify:true,legalComments:'inline',
 define:{'process.env.NODE_ENV':'"production"'}
})
