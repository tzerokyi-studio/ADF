"""Exact unsigned token unit rescaling, no metadata lookup or transfer."""
MAX = 2**256 - 1


def rescale_units(raw, source_decimals, target_decimals):
    if type(raw) is not int or not 0 <= raw <= MAX:
        raise ValueError('uint256 amount required')
    if any(type(d) is not int or not 0 <= d <= 255
           for d in (source_decimals, target_decimals)):
        raise ValueError('known uint8 decimals required')
    delta = target_decimals - source_decimals
    if delta >= 0:
        units = raw * 10**delta
        if units > MAX:
            raise OverflowError('target uint256 overflow')
        return units, 0
    return divmod(raw, 10**(-delta))
