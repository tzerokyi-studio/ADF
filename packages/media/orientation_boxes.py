"""Project pixel-edge boxes through one known EXIF orientation."""


def project(width, height, orientation, boxes):
    """Return (oriented size, tuple of mapped half-open integer boxes).

    Source coordinates are raw raster pixel edges, not already oriented.
    The caller establishes the original image identity and orientation tag.
    """
    if (any(type(v) is not int for v in (width, height, orientation))
            or width <= 0 or height <= 0 or not 1 <= orientation <= 8
            or not isinstance(boxes, (list, tuple))):
        raise ValueError('unsupported raster or orientation')
    w, h = width, height

    def point(x, y):
        return ((x, y), (w-x, y), (w-x, h-y), (x, h-y),
                (y, x), (h-y, x), (h-y, w-x), (y, w-x))[orientation-1]

    mapped = []
    for box in boxes:
        if (not isinstance(box, (list, tuple)) or len(box) != 4
                or any(type(v) is not int for v in box)):
            raise ValueError('unsupported box')
        x0, y0, x1, y1 = box
        if not (0 <= x0 < x1 <= w and 0 <= y0 < y1 <= h):
            raise ValueError('box outside source raster or empty')
        a, b = point(x0, y0), point(x1, y1)
        mapped.append((min(a[0], b[0]), min(a[1], b[1]),
                       max(a[0], b[0]), max(a[1], b[1])))
    return ((h, w) if orientation >= 5 else (w, h)), tuple(mapped)
