from PIL import Image, ImageDraw

def make_squircle(size, radius):
    # Create valid squircle mask for macOS icons
    # macOS icons are a specific shape, but a rounded rect with ~22% radius is a good approximation
    mask = Image.new('L', size, 0)
    draw = ImageDraw.Draw(mask)
    
    # Draw rounded rectangle
    # 1024x1024 icon -> ~225px radius
    r = int(size[0] * 0.22)
    draw.rounded_rectangle([(0, 0), size], radius=r, fill=255)
    return mask

import os

def process_icon():
    input_path = "assets/icon.png"
    iconset_dir = "daily_hero.iconset"
    
    if not os.path.exists(iconset_dir):
        os.makedirs(iconset_dir)
        
    try:
        img = Image.open(input_path).convert("RGBA")
        
        # Target content size (smaller than full frame to add padding/optical alignment)
        # Using 512px (50%)
        content_size = 512
        padding = (1024 - content_size) // 2
        
        # Resize source to content size
        img = img.resize((content_size, content_size), Image.Resampling.LANCZOS)
        
        # Create mask for the content size
        mask = make_squircle(img.size, 0)
        
        # Create full 1024x1024 canvas
        base_rounded = Image.new('RGBA', (1024, 1024), (0, 0, 0, 0))
        
        # Paste masked content in center
        base_rounded.paste(img, (padding, padding), mask)
        
        # Save the high-res rounded icon for the app binary to use
        base_rounded.save("assets/icon_rounded.png", "PNG")
        print("Saved assets/icon_rounded.png")
        
        # Sizes required by macOS
        # 16, 32, 64 (from 32@2x), 128, 256, 512, 1024
        sizes = [
            (16, "icon_16x16.png"),
            (32, "icon_16x16@2x.png"),
            (32, "icon_32x32.png"),
            (64, "icon_32x32@2x.png"),
            (128, "icon_128x128.png"),
            (256, "icon_128x128@2x.png"),
            (256, "icon_256x256.png"),
            (512, "icon_256x256@2x.png"),
            (512, "icon_512x512.png"),
            (1024, "icon_512x512@2x.png")
        ]
        
        for size, name in sizes:
            # Resize from the high-quality rounded base
            resized = base_rounded.resize((size, size), Image.Resampling.LANCZOS)
            out_path = os.path.join(iconset_dir, name)
            resized.save(out_path, "PNG")
            print(f"Generated {out_path}")
            
    except Exception as e:
        print(f"Error processing icon: {e}")

if __name__ == "__main__":
    process_icon()
