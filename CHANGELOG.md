# Changelog

## 0.1.0

### New
- First release of the ACIS Importer for SolidCraft 0.54.0 and later.
- Opens ACIS files, `.sat` text and `.sab` binary, as a new design with one Import feature holding the file's exact solids.
- Reads planes, cylinders, cones, spheres, tori and B-spline surfaces, with the file's own curves on surfaces as trims.
- Reads Spatial's and Autodesk ShapeManager's save formats, plain or scrambled.
- Places moved, turned and mirrored bodies where the file puts them.
- Scales files in inches or other units to millimetres and says so in the import report.
