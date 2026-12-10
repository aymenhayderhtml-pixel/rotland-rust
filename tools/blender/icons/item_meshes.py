"""Simple icon meshes for the non-weapon items in data/items.json.

Each builder returns a list of bmeshes (built in build coordinates, 1 unit = 1 m, z up).
Weapons do not live here: render_icons.py uses their weapon model scripts instead.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402
import warm_clothes_meshes  # noqa: E402
import saddle_icon  # noqa: E402


def _cyl(r0, r1, z0, z1, color, seg=10):
    return common.make_frustum(r0, r1, z0, z1, segments=seg, color=color)


def _box(size, loc, color, rot=(0.0, 0.0, 0.0)):
    bm = common.make_box(size, color=color)
    common.transform(bm, rot=rot, loc=loc)
    return bm


def _blob(subdiv, jitter, seed, radius, loc, color):
    return common.make_icosphere(subdiv=subdiv, jitter=jitter, seed=seed, radius=radius, loc=loc, color=color)


def _bottle(body, cap):
    return [_cyl(0.04, 0.04, 0.0, 0.16, body),
            _cyl(0.04, 0.018, 0.16, 0.19, body),
            _cyl(0.018, 0.018, 0.19, 0.21, body),
            _cyl(0.02, 0.02, 0.21, 0.245, cap)]


def canned_beans():
    return [_cyl(0.06, 0.06, 0.0, 0.12, "metal"),
            _cyl(0.061, 0.061, 0.04, 0.08, "brass"),
            _cyl(0.055, 0.055, 0.12, 0.125, "rock_light")]


def apple():
    return [_blob(2, 0.08, 1, (0.06, 0.06, 0.055), (0.0, 0.0, 0.06), "red_paint"),
            _cyl(0.003, 0.003, 0.10, 0.14, "bark_dark"),
            _box((0.05, 0.02, 0.02), (0.03, 0.0, 0.13), "leaf_mid", rot=(0.0, 0.0, 0.4))]


def raw_meat():
    return [_blob(2, 0.25, 3, (0.09, 0.06, 0.04), (0.0, 0.0, 0.04), "red_paint"),
            _blob(1, 0.2, 4, (0.03, 0.02, 0.012), (0.02, 0.01, 0.07), "white")]


def cooked_meat():
    return [_blob(2, 0.25, 5, (0.09, 0.06, 0.04), (0.0, 0.0, 0.04), "bark_light"),
            _blob(1, 0.2, 6, (0.05, 0.04, 0.02), (0.0, 0.0, 0.07), "wood_crate")]


def water_bottle():
    return _bottle("gown_blue", "water_blue")


def dirty_water():
    return _bottle("dirt", "bark_dark")


def boiled_water():
    return _bottle("water_blue", "metal")


def water_filter():
    return [_cyl(0.05, 0.05, 0.0, 0.14, "metal"),
            _cyl(0.052, 0.052, 0.04, 0.06, "brass"),
            _cyl(0.052, 0.052, 0.10, 0.12, "brass"),
            _cyl(0.02, 0.02, 0.14, 0.18, "wood_crate")]


def gas_mask():
    return [_box((0.16, 0.10, 0.12), (0.0, 0.0, 0.08), "gun_black"),
            _box((0.045, 0.01, 0.035), (-0.04, -0.055, 0.11), "glass_dark"),
            _box((0.045, 0.01, 0.035), (0.04, -0.055, 0.11), "glass_dark"),
            _cyl(0.028, 0.032, -0.06, 0.0, "metal")]


def mask_filter():
    return [_cyl(0.04, 0.04, 0.0, 0.09, "brass"),
            _cyl(0.042, 0.042, 0.0, 0.015, "gun_black"),
            _cyl(0.042, 0.042, 0.075, 0.09, "gun_black")]


def soda():
    return [_cyl(0.035, 0.035, 0.0, 0.12, "soda_purple"),
            _cyl(0.036, 0.036, 0.05, 0.075, "white"),
            _cyl(0.03, 0.03, 0.12, 0.125, "rock_light")]


def bandage():
    return [_cyl(0.06, 0.06, 0.0, 0.04, "white", seg=12),
            _box((0.10, 0.02, 0.005), (0.0, 0.0, 0.0425), "red_paint"),
            _box((0.02, 0.10, 0.005), (0.0, 0.0, 0.0425), "red_paint")]


def medkit():
    return [_box((0.20, 0.12, 0.14), (0.0, 0.0, 0.07), "white"),
            _box((0.12, 0.006, 0.04), (0.0, -0.061, 0.07), "red_paint"),
            _box((0.04, 0.006, 0.12), (0.0, -0.061, 0.07), "red_paint"),
            _box((0.06, 0.03, 0.02), (0.0, 0.0, 0.155), "metal")]


def pistol_ammo():
    return [_box((0.16, 0.10, 0.10), (0.0, 0.0, 0.05), "brass"),
            _box((0.165, 0.035, 0.02), (0.0, 0.0, 0.10), "gun_black")]


def revolver_ammo():
    # Dark leather/brown ammo box with a brass band and 3 upright magnum rounds
    bms = [_box((0.14, 0.10, 0.06), (0.0, 0.0, 0.03), "bark_dark"),
           _box((0.144, 0.104, 0.014), (0.0, 0.0, 0.055), "brass")]
    for x in (-0.036, 0.0, 0.036):
        casing = common.make_frustum(0.013, 0.013, 0.060, 0.105, segments=8, center=(x, 0.0), color="brass")
        bullet = common.make_frustum(0.012, 0.005, 0.105, 0.130, segments=8, center=(x, 0.0), color="red_paint")
        bms.extend([casing, bullet])
    return bms


def wood():
    return [_box((0.36, 0.10, 0.04), (0.0, 0.0, 0.02), "wood_crate"),
            _box((0.36, 0.10, 0.04), (0.01, 0.0, 0.06), "bark_light"),
            _box((0.36, 0.10, 0.04), (0.0, 0.0, 0.10), "wood_crate")]


def _bent_sheet(length, width, thick, height, center, yaw, flat, flange):
    """A bent plate: a flat part plus an upright flange along one long edge (sheet metal, not a slab)."""
    cx, cy, cz = center
    flat_bm = _box((length, width, thick), (cx, cy, cz + thick / 2), flat, rot=(0.0, 0.0, yaw))
    # The flange sits on the flat part's +y edge, turned with the sheet
    off_x = -math.sin(yaw) * width / 2
    off_y = math.cos(yaw) * width / 2
    flange_bm = _box((length, thick, height), (cx + off_x, cy + off_y, cz + height / 2), flange,
                     rot=(0.0, 0.0, yaw))
    return [flat_bm, flange_bm]


def _pipe(radius, length, loc, color, yaw=0.0):
    """A short pipe lying along x, turned by yaw around z."""
    bm = common.make_frustum(radius, radius, -length / 2, length / 2, segments=8, color=color)
    common.transform(bm, rot=(0.0, math.pi / 2, yaw), loc=loc)
    return bm


def _hex(radius, z0, z1, xy, color):
    """Hex nut or bolt head (6 sides reads as a nut at icon size)."""
    return common.make_frustum(radius, radius, z0, z1, segments=6, center=xy, color=color)


def scrap_metal():
    # Rust (orange-brown and red) on the sheets, grey steel on the flanges, pipe, nut and bolt
    return [*_bent_sheet(0.24, 0.14, 0.024, 0.08, (-0.02, -0.02, 0.0), 0.35, "wood_crate", "rock_mid"),
            *_bent_sheet(0.18, 0.13, 0.024, 0.07, (0.07, 0.04, 0.06), -0.7, "red_paint", "metal"),
            _pipe(0.03, 0.22, (-0.04, -0.12, 0.03), "metal", yaw=0.15),
            _hex(0.035, 0.0, 0.03, (0.12, -0.08), "metal"),
            _hex(0.012, 0.0, 0.07, (0.11, 0.10), "rock_light"),
            _hex(0.025, 0.07, 0.09, (0.11, 0.10), "rock_light")]


def cloth():
    return [_box((0.22, 0.16, 0.03), (0.0, 0.0, 0.015), "white"),
            _box((0.16, 0.12, 0.03), (0.02, 0.0, 0.045), "white", rot=(0.0, 0.0, -0.15)),
            _box((0.16, 0.01, 0.005), (0.02, 0.0, 0.062), "rock_light", rot=(0.0, 0.0, -0.15))]


def seeds_wheat():
    return [_blob(2, 0.12, 9, (0.09, 0.07, 0.09), (0.0, 0.0, 0.09), "wood_crate"),
            _cyl(0.025, 0.025, 0.13, 0.19, "bark_light"),
            _box((0.07, 0.01, 0.05), (0.0, -0.07, 0.09), "brass")]


def flashlight():
    return [_cyl(0.025, 0.025, 0.0, 0.16, "gun_black"),
            _cyl(0.026, 0.026, 0.08, 0.10, "brass"),
            _cyl(0.032, 0.032, 0.16, 0.21, "metal"),
            _cyl(0.028, 0.028, 0.21, 0.215, "white")]


def shells_12g():
    # A red shell box with a brass band at the top, like a box of 12 gauge shells
    return [_box((0.12, 0.08, 0.06), (0.0, 0.0, 0.03), "red_paint"),
            _box((0.125, 0.082, 0.015), (0.0, 0.0, 0.065), "brass")]


def flare_shells():
    # A red flare-shell box with a brass band and two fat shells standing in it
    bms = [_box((0.10, 0.075, 0.05), (0.0, 0.0, 0.025), "red_paint"),
           _box((0.104, 0.078, 0.012), (0.0, 0.0, 0.05), "brass")]
    for x in (-0.024, 0.024):
        bms.append(common.make_frustum(0.013, 0.013, 0.05, 0.10, segments=8, center=(x, 0.0),
                                       color="bark_light"))
        bms.append(common.make_frustum(0.012, 0.008, 0.10, 0.12, segments=8, center=(x, 0.0),
                                       color="red_paint"))
    return bms


def rifle_rounds():
    # A dark rifle ammo box with a brass strip, so it reads apart from the shells
    return [_box((0.16, 0.10, 0.07), (0.0, 0.0, 0.035), "gun_black"),
            _box((0.165, 0.102, 0.015), (0.0, 0.0, 0.075), "brass")]


def ammo_762():
    # An olive 7.62 mm ammo box with a brass strip, so it reads apart from the rifle rounds
    return [_box((0.16, 0.10, 0.07), (0.0, 0.0, 0.035), "cloth_olive"),
            _box((0.165, 0.102, 0.015), (0.0, 0.0, 0.075), "brass")]


def fuel_can():
    return [_box((0.22, 0.14, 0.30), (0.0, 0.0, 0.15), "red_paint"),
            _box((0.10, 0.03, 0.04), (0.0, 0.0, 0.33), "metal"),
            _cyl(0.012, 0.012, 0.30, 0.36, "metal")]


def campfire_kit():
    # A ring of grey stones with two crossed logs in the middle, the kit that makes a campfire
    stones = [_blob(1, 0.2, 20 + i, (0.04, 0.035, 0.03),
                    (0.09 * math.cos(i * math.pi / 4), 0.09 * math.sin(i * math.pi / 4), 0.025), "rock_mid")
              for i in range(8)]
    return [*stones,
            _box((0.22, 0.045, 0.045), (0.0, 0.0, 0.05), "bark_light", rot=(0.0, 0.0, 0.35)),
            _box((0.045, 0.22, 0.045), (0.0, 0.0, 0.085), "wood_crate", rot=(0.0, 0.0, -0.35))]


def hide():
    # A folded deer hide: a flat pelt in two layers (leather under, fur on top), so it reads as skin
    return [_box((0.24, 0.18, 0.025), (0.0, 0.0, 0.0125), "leather"),
            _box((0.22, 0.16, 0.012), (0.0, 0.0, 0.03), "deer_fur"),
            _box((0.06, 0.05, 0.014), (0.08, 0.05, 0.04), "deer_pale")]


def antler():
    # One antler: a main beam with two tines, the thing a buck sheds
    return [_box((0.03, 0.03, 0.22), (0.0, 0.0, 0.11), "antler", rot=(0.0, 0.0, 0.12)),
            _box((0.025, 0.025, 0.10), (0.04, 0.0, 0.15), "antler", rot=(0.0, 0.6, 0.0)),
            _box((0.025, 0.025, 0.08), (-0.03, 0.0, 0.19), "antler", rot=(0.0, -0.5, 0.0))]


# Farming (V12-03): the tools reuse their farming model parts, the crops and food are simple shapes.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "farming"))
import farming_parts  # noqa: E402
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "weapons"))
import arrow as arrow_weapon  # noqa: E402
import crossbow_bolt as crossbow_bolt_weapon  # noqa: E402
import grenade as grenade_weapon  # noqa: E402
import attachments as weapon_attachments  # noqa: E402


class _Bag:
    """Stands in for common.Model in the farming scripts: keeps the bmeshes they add."""

    def __init__(self):
        self.bms = []

    def add(self, bm):
        self.bms.append(bm)

    def add_collider(self, label, bm):
        pass

    def add_empty(self, label, loc):
        pass


def _farm_part(build):
    bag = _Bag()
    build(bag)
    return bag.bms


def hoe():
    return _farm_part(farming_parts.hoe)


def watering_can():
    return _farm_part(farming_parts.watering_can)


def seeds_potato():
    return [_blob(2, 0.12, 22, (0.07, 0.06, 0.06), (0.0, 0.0, 0.06), "potato_brown"),
            _box((0.02, 0.02, 0.07), (0.0, 0.0, 0.14), "sprout_green")]


def seeds_carrot():
    return [_box((0.12, 0.015, 0.16), (0.0, 0.0, 0.08), "carrot_orange"),
            _box((0.05, 0.015, 0.05), (0.0, 0.0, 0.17), "crop_green")]


def wheat():
    stalks = []
    for x in (-0.05, 0.0, 0.05):
        stalks.append(_box((0.02, 0.02, 0.28), (x, 0.0, 0.14), "crop_green"))
        stalks.append(_box((0.05, 0.03, 0.10), (x, 0.0, 0.31), "wheat_gold"))
    return stalks


def potato():
    return [_blob(2, 0.15, 21, (0.10, 0.08, 0.06), (0.0, 0.0, 0.06), "potato_brown"),
            _box((0.02, 0.02, 0.01), (0.04, 0.03, 0.11), "bark_dark")]


def carrot():
    return [common.make_frustum(0.0, 0.05, 0.0, 0.30, segments=6, color="carrot_orange"),
            _box((0.14, 0.02, 0.12), (0.0, 0.0, 0.36), "crop_green"),
            _box((0.02, 0.14, 0.10), (0.0, 0.0, 0.34), "crop_green")]


def bread():
    return [_blob(2, 0.08, 23, (0.12, 0.08, 0.06), (0.0, 0.0, 0.06), "wheat_gold"),
            _box((0.06, 0.03, 0.01), (0.0, 0.0, 0.11), "bark_light")]


def baked_potato():
    return [_blob(2, 0.12, 24, (0.09, 0.08, 0.07), (0.0, 0.0, 0.07), "potato_brown"),
            _box((0.07, 0.012, 0.01), (0.0, 0.0, 0.13), "rock_light")]


def vegetable_stew():
    # A metal bowl with stew, orange carrot pieces and green potato bits
    return [common.make_frustum(0.10, 0.07, 0.0, 0.08, segments=8, color="metal"),
            common.make_frustum(0.085, 0.085, 0.07, 0.085, segments=8, color="carrot_orange"),
            _box((0.03, 0.03, 0.03), (0.02, 0.02, 0.09), "crop_green"),
            _box((0.03, 0.03, 0.03), (-0.03, -0.02, 0.09), "crop_green")]


def arrow():
    bag = _Bag()
    arrow_weapon.build(bag)
    return bag.bms


def crossbow_bolt():
    bag = _Bag()
    crossbow_bolt_weapon.build(bag)
    return bag.bms


def grenade():
    bag = _Bag()
    grenade_weapon.build(bag)
    return bag.bms


def arrow_broken():
    # An arrow snapped in two: the two halves meet at the jagged fracture vertex in an angled V
    bag = _Bag()
    arrow_weapon.build(bag)
    # Front half: ferrule, blade, edge, sinew wrap (indices 0..3)
    front_bms = bag.bms[:4]
    # Broken front shaft from y = -0.260 to -0.075 with jagged splinters at the break
    front_bms.append(arrow_weapon.cyl_y(0.0042, 0.0042, -0.260, -0.075, "wood_crate", segments=8))
    front_bms.append(_box((0.003, 0.024, 0.002), (0.001, -0.268, 0.001), "wood_crate"))
    front_bms.append(_box((0.002, 0.018, 0.002), (-0.002, -0.265, -0.001), "bark_light"))

    # Rear half: feathers, bindings, nock, slit (indices 5..11; omit full shaft at index 4)
    rear_bms = bag.bms[5:]
    # Broken rear shaft from y = -0.710 to -0.440 with jagged splinters at the break
    rear_bms.append(arrow_weapon.cyl_y(0.0042, 0.0042, -0.710, -0.440, "wood_crate", segments=8))
    rear_bms.append(_box((0.003, 0.024, 0.002), (0.001, -0.432, 0.001), "wood_crate"))
    rear_bms.append(_box((0.002, 0.018, 0.002), (-0.002, -0.435, -0.001), "bark_light"))

    # Front piece: place break at origin, rotate arm up-right
    for bm in front_bms:
        common.transform(bm, loc=(0.0, 0.260, 0.0))
        common.transform(bm, rot=(0.0, 0.0, -0.40))

    # Rear piece: place break adjacent to origin, angle arm down-left
    for bm in rear_bms:
        common.transform(bm, loc=(0.018, 0.435, 0.005))
        common.transform(bm, rot=(0.0, 0.0, 0.55))

    return front_bms + rear_bms


def _book(cover, spine, emblem):
    """A closed hardcover book: covers, page block, spine band and a small emblem on top."""
    bms = [
        _box((0.24, 0.17, 0.028), (0.0, 0.0, 0.014), cover),
        _box((0.226, 0.156, 0.048), (0.004, 0.0, 0.052), "white"),
        _box((0.24, 0.17, 0.028), (0.0, 0.0, 0.09), cover),
        _box((0.045, 0.17, 0.118), (-0.098, 0.0, 0.059), spine),
        _box((0.07, 0.07, 0.006), (0.03, 0.0, 0.107), emblem),
    ]
    for bm in bms:
        common.transform(bm, rot=(0.12, 0.0, 0.4))
    return bms


def _book_builder(cover, spine, emblem):
    def build():
        return _book(cover, spine, emblem)
    return build


def _ingot(color):
    # A tapered metal bar: wide base, narrower top, a bright top face
    return [_box((0.24, 0.11, 0.05), (0.0, 0.0, 0.025), color),
            _box((0.20, 0.09, 0.035), (0.0, 0.0, 0.065), color),
            _box((0.21, 0.10, 0.006), (0.0, 0.0, 0.085), "rock_light")]


def iron_ingot():
    return _ingot("metal")


def copper_ingot():
    return _ingot("rust")


def silver_ingot():
    return _ingot("chrome")


def gold_ingot():
    return _ingot("brass")


def brass():
    # Three short brass rods standing together
    return [common.make_frustum(0.025, 0.025, 0.0, 0.16 - abs(x) * 0.5, segments=8,
                                center=(x, 0.0), color="brass")
            for x in (-0.05, 0.0, 0.05)]


def brass_casing():
    # One empty cartridge case: brass body, dark open mouth
    return [_cyl(0.03, 0.03, 0.0, 0.12, "brass"),
            _cyl(0.03, 0.022, 0.12, 0.135, "gun_black"),
            _cyl(0.032, 0.032, 0.0, 0.012, "brass")]


def glass():
    # A small pane with a dark frame
    return [_box((0.18, 0.012, 0.16), (0.0, 0.0, 0.085), "glass_tint"),
            _box((0.20, 0.024, 0.018), (0.0, 0.0, 0.009), "rock_dark"),
            _box((0.20, 0.024, 0.018), (0.0, 0.0, 0.161), "rock_dark"),
            _box((0.018, 0.024, 0.16), (-0.091, 0.0, 0.085), "rock_dark"),
            _box((0.018, 0.024, 0.16), (0.091, 0.0, 0.085), "rock_dark")]


def gunpowder():
    # A dark powder keg with metal hoops
    return [_cyl(0.07, 0.07, 0.0, 0.15, "gun_black", seg=12),
            _cyl(0.072, 0.072, 0.02, 0.04, "metal", seg=12),
            _cyl(0.072, 0.072, 0.11, 0.13, "metal", seg=12),
            _cyl(0.05, 0.05, 0.15, 0.17, "bark_dark", seg=12)]


def leather():
    # A rolled hide standing on end
    return [_cyl(0.09, 0.09, 0.0, 0.10, "leather", seg=12),
            _box((0.18, 0.05, 0.02), (0.0, 0.0, 0.11), "leather", rot=(0.0, 0.2, 0.0)),
            _cyl(0.05, 0.05, 0.0, 0.105, "deer_fur", seg=12)]


# V10 W5 B3: the placeable traps.
def trap_spike_strip():
    bms = [_box((0.34, 0.10, 0.02), (0.0, 0.0, 0.01), "metal"),
           _box((0.36, 0.03, 0.015), (0.0, 0.05, 0.03), "rust")]
    for x in (-0.12, -0.04, 0.04, 0.12):
        for y in (-0.025, 0.025):
            bms.append(common.make_frustum(0.014, 0.001, 0.02, 0.09, segments=4,
                                           center=(x, y), color="chrome"))
    return bms


def trap_barbed_wire():
    bms = [_box((0.02, 0.02, 0.16), (-0.14, 0.0, 0.08), "wood_crate"),
           _box((0.02, 0.02, 0.16), (0.14, 0.0, 0.08), "wood_crate"),
           _box((0.30, 0.006, 0.006), (0.0, 0.0, 0.10), "chrome")]
    for x in (-0.09, -0.03, 0.03, 0.09):
        bms.append(_box((0.05, 0.006, 0.006), (x, 0.0, 0.10), "chrome", rot=(0.0, 0.8, 0.0)))
        bms.append(_box((0.006, 0.05, 0.006), (x, 0.0, 0.10), "chrome", rot=(0.0, 0.0, 0.8)))
    return bms


def trap_blade():
    bms = [_box((0.2, 0.2, 0.03), (0.0, 0.0, 0.015), "rust"),
           _cyl(0.03, 0.03, 0.03, 0.09, "metal")]
    for k in range(4):
        a = k * math.pi / 2 + math.pi / 4
        x, y = math.cos(a) * 0.06, math.sin(a) * 0.06
        bms.append(_box((0.14, 0.02, 0.008), (x, y, 0.09), "chrome", rot=(0.0, 0.0, a)))
    return bms


def trap_tripwire_flare():
    return [_box((0.02, 0.02, 0.14), (-0.13, 0.0, 0.07), "bark_dark"),
            _box((0.02, 0.02, 0.14), (0.13, 0.0, 0.07), "bark_dark"),
            _box((0.28, 0.005, 0.005), (0.0, 0.0, 0.08), "chrome"),
            _cyl(0.022, 0.022, 0.0, 0.09, "red_paint"),
            _cyl(0.024, 0.024, 0.03, 0.05, "white"),
            _cyl(0.014, 0.014, 0.09, 0.11, "metal")]


def trap_auto_turret():
    bms = [_box((0.05, 0.05, 0.10), (0.0, 0.0, 0.05), "metal"),
           _box((0.12, 0.08, 0.07), (0.0, 0.0, 0.13), "gun_black"),
           _box((0.02, 0.16, 0.02), (0.0, 0.08, 0.14), "gun_black"),
           _box((0.06, 0.05, 0.05), (0.07, 0.0, 0.11), "rust"),
           _cyl(0.01, 0.01, 0.13, 0.2, "brass")]
    for a in (0.4, 2.5, 4.6):
        bms.append(_box((0.03, 0.03, 0.09),
                        (math.cos(a) * 0.05, math.sin(a) * 0.05, 0.045), "metal",
                        rot=(0.3 * math.sin(a), 0.3 * math.cos(a), 0.0)))
    return bms


# V10 W6 C4: the gadgets.
def smoke_grenade():
    bms = [_cyl(0.05, 0.05, 0.0, 0.17, "rock_mid", seg=12),
           _cyl(0.052, 0.052, 0.035, 0.06, "white", seg=12),
           _cyl(0.052, 0.052, 0.11, 0.135, "wheat_gold", seg=12),
           _cyl(0.03, 0.03, 0.17, 0.2, "metal"),
           _box((0.02, 0.11, 0.012), (0.02, -0.04, 0.2), "chrome"),
           _box((0.03, 0.02, 0.02), (0.02, 0.02, 0.205), "gun_black")]
    for i in range(8):
        a = i * math.pi / 4
        bms.append(_box((0.014, 0.006, 0.006),
                        (0.065 + 0.016 * math.cos(a), 0.0, 0.21 + 0.016 * math.sin(a)),
                        "brass", rot=(0.0, a, 0.0)))
    return bms


def hand_flare():
    return [_cyl(0.026, 0.026, 0.0, 0.26, "shirt_red", seg=12),
            _cyl(0.027, 0.027, 0.08, 0.15, "white", seg=12),
            _cyl(0.028, 0.028, 0.26, 0.3, "gun_black", seg=12),
            _cyl(0.018, 0.018, 0.3, 0.325, "rock_dark", seg=8),
            _box((0.018, 0.024, 0.02), (0.024, 0.0, 0.285), "chrome")]


def noise_decoy():
    bms = [_box((0.15, 0.1, 0.13), (0.0, 0.0, 0.065), "cloth_olive"),
           _box((0.1, 0.012, 0.08), (0.0, -0.052, 0.07), "gun_black"),
           _box((0.09, 0.008, 0.01), (0.0, 0.0, 0.135), "metal"),
           _box((0.02, 0.015, 0.015), (0.055, -0.02, 0.137), "chrome"),
           _cyl(0.045, 0.045, 0.0, 0.01, "gun_black", seg=12)]
    for i in range(3):
        bms.append(_box((0.08, 0.008, 0.008), (0.0, -0.058, 0.045 + i * 0.02), "metal"))
    bms.append(_box((0.006, 0.006, 0.15), (-0.065, 0.05, 0.2), "chrome", rot=(0.2, 0.3, 0.0)))
    bms.append(_cyl(0.012, 0.012, 0.135, 0.15, "red_paint", seg=6))
    return bms


def bear_trap():
    bms = [_cyl(0.16, 0.16, 0.0, 0.025, "rust", seg=14),
           _cyl(0.07, 0.07, 0.025, 0.04, "metal", seg=10),
           _cyl(0.02, 0.02, 0.04, 0.06, "chrome", seg=8)]
    for s in (-1, 1):
        bms.append(_box((0.3, 0.03, 0.02), (0.0, 0.0, 0.07), "metal",
                        rot=(0.0, s * 0.35, 0.0)))
        for i in range(5):
            x = -0.12 + i * 0.06
            bms.append(common.make_frustum(0.008, 0.001, 0.08, 0.12, segments=4,
                                           center=(x, 0.0), color="chrome"))
    for s in (-1, 1):
        bms.append(_cyl(0.025, 0.025, 0.0, 0.05, "gun_black", seg=8))
    return bms


def c4_charge():
    bms = [_box((0.26, 0.15, 0.09), (0.0, 0.0, 0.045), "cloth_olive"),
           _box((0.03, 0.16, 0.095), (-0.07, 0.0, 0.045), "gun_black"),
           _box((0.03, 0.16, 0.095), (0.07, 0.0, 0.045), "gun_black"),
           _box((0.1, 0.07, 0.03), (0.05, 0.03, 0.105), "rock_dark"),
           _box((0.065, 0.04, 0.006), (0.05, 0.03, 0.122), "red_paint"),
           _box((0.02, 0.02, 0.01), (-0.06, -0.04, 0.095), "chrome")]
    for x in (-0.1, 0.0, 0.1):
        bms.append(_cyl(0.012, 0.012, 0.0, 0.05, "brass", seg=6))
        bms.append(_box((0.006, 0.006, 0.08), (x, -0.08, 0.06), "red_paint" if x < 0 else "gun_black",
                        rot=(0.6, 0.0, 0.0)))
    return bms


def detonator():
    return [_box((0.12, 0.09, 0.13), (0.0, 0.0, 0.065), "red_paint"),
            _box((0.1, 0.06, 0.06), (0.0, 0.02, 0.03), "gun_black"),
            _cyl(0.014, 0.014, 0.13, 0.2, "chrome", seg=8),
            _cyl(0.045, 0.045, 0.2, 0.225, "metal", seg=10),
            _cyl(0.05, 0.05, 0.225, 0.238, "rust", seg=10),
            _cyl(0.018, 0.018, 0.0, 0.02, "brass", seg=8),
            _box((0.012, 0.02, 0.07), (0.065, -0.02, 0.08), "chrome"),
            _cyl(0.012, 0.012, 0.0, 0.025, "gun_black", seg=6)]


BUILDERS = {
    "arrow": arrow,
    "arrow_broken": arrow_broken,
    "hide": hide,
    "antler": antler,
    "brass": brass,
    "brass_casing": brass_casing,
    "copper_ingot": copper_ingot,
    "glass": glass,
    "gold_ingot": gold_ingot,
    "gunpowder": gunpowder,
    "iron_ingot": iron_ingot,
    "leather": leather,
    "silver_ingot": silver_ingot,
    "campfire_kit": campfire_kit,
    "fuel_can": fuel_can,
    "canned_beans": canned_beans,
    "shells_12g": shells_12g,
    "flare_shells": flare_shells,
    "rifle_rounds": rifle_rounds,
    "ammo_762": ammo_762,
    "apple": apple,
    "raw_meat": raw_meat,
    "cooked_meat": cooked_meat,
    "water_bottle": water_bottle,
    "dirty_water": dirty_water,
    "boiled_water": boiled_water,
    "water_filter": water_filter,
    "gas_mask": gas_mask,
    "mask_filter": mask_filter,
    "soda": soda,
    "bandage": bandage,
    "medkit": medkit,
    "pistol_ammo": pistol_ammo,
    "wood": wood,
    "scrap_metal": scrap_metal,
    "cloth": cloth,
    "seeds_wheat": seeds_wheat,
    "flashlight": flashlight,
    "seeds_potato": seeds_potato,
    "seeds_carrot": seeds_carrot,
    "wheat": wheat,
    "potato": potato,
    "carrot": carrot,
    "hoe": hoe,
    "watering_can": watering_can,
    "bread": bread,
    "baked_potato": baked_potato,
    "vegetable_stew": vegetable_stew,
    "warm_jacket": warm_clothes_meshes.warm_jacket,
    "wool_hat": warm_clothes_meshes.wool_hat,
    "desert_scarf": warm_clothes_meshes.desert_scarf,
    "hand_warmer": warm_clothes_meshes.hand_warmer,
    # V10 S2 clothing
    "cloth_cap": warm_clothes_meshes.cloth_cap,
    "wool_beanie": warm_clothes_meshes.wool_beanie,
    "cotton_shirt": warm_clothes_meshes.cotton_shirt,
    "flannel_shirt": warm_clothes_meshes.flannel_shirt,
    "thermal_undershirt": warm_clothes_meshes.thermal_undershirt,
    "denim_jacket": warm_clothes_meshes.denim_jacket,
    "leather_jacket": warm_clothes_meshes.leather_jacket,
    "rain_coat": warm_clothes_meshes.rain_coat,
    "puffer_jacket": warm_clothes_meshes.puffer_jacket,
    "jeans": warm_clothes_meshes.jeans,
    "cargo_pants": warm_clothes_meshes.cargo_pants,
    "sneakers": warm_clothes_meshes.sneakers,
    "work_boots": warm_clothes_meshes.work_boots,
    "work_gloves": warm_clothes_meshes.work_gloves,
    "bandana": warm_clothes_meshes.bandana,
    "balaclava": warm_clothes_meshes.balaclava,
    "revolver_ammo": revolver_ammo,
    "crossbow_bolt": crossbow_bolt,
    "grenade": grenade,
    "saddle": saddle_icon.saddle,
    "book_medicine": _book_builder("red_paint", "white", "white"),
    "book_engineering": _book_builder("metal", "rock_dark", "brass"),
    "book_stealth": _book_builder("gun_black", "rock_dark", "metal"),
    "book_mechanics": _book_builder("rust", "metal", "chrome"),
    "book_leadership": _book_builder("brass", "bark_dark", "white"),
    "book_combat": _book_builder("shirt_red", "gun_black", "brass"),
    "book_hunting": _book_builder("cloth_olive", "leather", "antler"),
    "book_cooking": _book_builder("carrot_orange", "wheat_gold", "white"),
    "book_agility": _book_builder("leaf_mid", "bark_dark", "white"),
    "book_farming": _book_builder("crop_green", "soil_dark", "wheat_gold"),
    "trap_spike_strip": trap_spike_strip,
    "trap_barbed_wire": trap_barbed_wire,
    "trap_blade": trap_blade,
    "trap_tripwire_flare": trap_tripwire_flare,
    "trap_auto_turret": trap_auto_turret,
    # V10 W6 C4 gadgets
    "smoke_grenade": smoke_grenade,
    "hand_flare": hand_flare,
    "noise_decoy": noise_decoy,
    "bear_trap": bear_trap,
    "c4_charge": c4_charge,
    "detonator": detonator,
    **weapon_attachments.ICON_BUILDERS,
}
