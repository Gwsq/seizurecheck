"""Planes of the stripe search come as fresh zero pages from the system, instead of being written full of zeros."""
p='crates/seizurecheck-core/src/pattern/scan.rs'; s=open(p).read()
a="""            } else {
                out.clear();
                out.resize(plane_len, 0);
            }
            dirty.clear();
            dirty.resize(band_words, 0);
"""
assert s.count(a)==1, s.count(a)
s=s.replace(a,"""            } else {
                *out = Vec::new();
                *out = vec![0; plane_len];
            }
            dirty.clear();
            dirty.resize(band_words, 0);
""")
open(p,'w').write(s)
