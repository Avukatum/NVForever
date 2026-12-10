# In first person, does Leather Armor, Reinforced show a right sleeve and no shoulder pads?

Priority: P3
Needs: any save; a person at the keyboard (first person, a pistol down its sights);
screenshots. The console's `player.additem 001264FE 1` and `player.equipitem 001264FE`
give the armour, `player.additem 000E3778 1` the 9mm Pistol.
Spec: #5839, docs/spec-notes/actors.md §1.2.

**NVForever now.** The armour's model `armor\leatherarmor\m\mark2leather.nif` keeps the
right sleeve as body part 5 of a shape named `Armor:0`, together with both shoulder pads
(5000 and 3000) and seven torso vertices (0) [observed: `fnvtool nif decode`, partitions'
bones and extents]. Plain Leather Armor (`outfitm.nif`) names the same sleeve `Arms` and
keeps its pads in `Upperbody`. The reinforced armour's `Arms01:0` is only a collar and a
wrist cuff. Since #5839 the first-person arms draw body part 5 of
`Armor:0` alone, so the right forearm is sleeved as with plain Leather Armor and no pad is
drawn (`fnv_actor::first_person::limb_in_other_shape`) [hypothesis: the original draws the
sleeve and leaves the pads out, as it does with plain Leather Armor; not checked]. Before,
the arms drew none of `Armor:0` (no right sleeve) and, with the body in first person on,
the third-person body kept all of it, sleeve and pads, in front of the eye.

**Steps in the original.** Wear Leather Armor, Reinforced, draw the 9mm Pistol in first
person and take a screenshot held at the hip and one down the sights; then the same with
plain Leather Armor (0x00020423) for comparison. Look down a little in each.

**Report.** Whether the right forearm is sleeved in leather up to the glove; whether any
shoulder pad or piece of leather above the forearm is in the view, at the hip or down the
sights; and whether the two armours look alike there.
