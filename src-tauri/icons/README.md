# App Icons

Place application icons in this directory for Tauri to use during bundling.

## Required Icons

| File | Platform | Size |
|------|----------|------|
| `icon.ico` | Windows | Multi-resolution (16, 32, 48, 64, 128, 256) |
| `icon.icns` | macOS | Multi-resolution |
| `32x32.png` | Linux / General | 32x32 pixels |
| `128x128.png` | Linux / General | 128x128 pixels |
| `128x128@2x.png` | Linux (HiDPI) | 256x256 pixels |
| `icon.png` | Fallback | 512x512 or 1024x1024 pixels |
| `Square30x30Logo.png` | Windows Store | 30x30 pixels |
| `Square44x44Logo.png` | Windows Store | 44x44 pixels |
| `Square71x71Logo.png` | Windows Store | 71x71 pixels |
| `Square89x89Logo.png` | Windows Store | 89x89 pixels |
| `Square107x107Logo.png` | Windows Store | 107x107 pixels |
| `Square142x142Logo.png` | Windows Store | 142x142 pixels |
| `Square150x150Logo.png` | Windows Store | 150x150 pixels |
| `Square284x284Logo.png` | Windows Store | 284x284 pixels |
| `Square310x310Logo.png` | Windows Store | 310x310 pixels |
| `StoreLogo.png` | Windows Store | 50x50 pixels |

## Generating Icons

You can use the Tauri CLI to generate all required icon sizes from a single source:

```bash
npm run tauri icon path/to/source-icon.png
```

The source icon should be at least 1024x1024 pixels in PNG format with transparency.

## Design Guidelines

- Use a simple, recognizable design that works at small sizes
- Include transparency for non-rectangular icons
- Test visibility on both light and dark backgrounds
- The icon should represent the Squicky Player brand (play button motif)
