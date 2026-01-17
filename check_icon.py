from PIL import Image

def check_transparency():
    path = "assets/icon_rounded.png"
    img = Image.open(path).convert("RGBA")
    
    # Check top-left pixel (should be transparent if rounded)
    # 0,0 is usually cut off by the mask
    pixel = img.getpixel((0, 0))
    print(f"Top-left (0,0) pixel RGBA: {pixel}")
    
    if pixel[3] == 0:
        print("PASS: Corners appear transparent.")
    else:
        print(f"FAIL: Corner is not transparent (Alpha={pixel[3]}).")

if __name__ == "__main__":
    check_transparency()
