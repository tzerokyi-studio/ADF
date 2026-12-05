"""Scoped policy predicate for observed Blender raster GPU evidence, not hardware discovery."""
_SOFTWARE = ("llvmpipe", "softpipe", "swrast", "swiftshader", "software", "lavapipe", "basic render", "warp")
_HARDWARE = ("nvidia", "geforce", "quadro", "rtx", "amd", "radeon", "intel", "apple", "arc", "iris")

def raster_ready(vendor, renderer, backend, expected_backend, rendered):
    """Fail closed on incomplete, software, unsupported/unknown or mismatched observations."""
    if rendered is not True or not all(isinstance(x, str) and x.strip()
                                       for x in (vendor, renderer, backend, expected_backend)):
        return False
    identity = (vendor + " " + renderer).lower()
    if any(x in identity for x in _SOFTWARE):
        return False
    if backend.strip().upper() != expected_backend.strip().upper():
        return False
    return any(x in identity for x in _HARDWARE)
