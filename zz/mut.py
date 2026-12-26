import sys
r='crates/seizurecheck-core/src/'
def m(f,a,b):
    s=open(r+f).read(); assert s.count(a)==1,(s.count(a),a); open(r+f,'w').write(s.replace(a,b))
k=sys.argv[1]; P='flash/counting/pack.rs'
if k=='twins': m('analysis/counting.rs','                self.copy_shared_blocks(ci, pi, &detached);\n                self.countings','                let _ = pi;\n                self.countings')
if k=='age': m(P,'starts >> starts.trailing_zeros();','(starts >> starts.trailing_zeros()) & !2;')
if k=='pause': m(P,'(low & (u32::MAX >> (31 - age))) | PAUSE','low & (u32::MAX >> (31 - age))')
if k=='last': m(P,'let last = dated(extract_u6(&core.last_tr_off, pixel));','let last: Option<FrameNumber> = None;')
if k=='spill': m(P,'starts >> SPILL_BASE) & u64::from(SPILL_STARTS)','starts >> (SPILL_BASE + 1)) & u64::from(SPILL_STARTS)')
if k=='window': m(P,'< STARTS.count_ones()\n            })','< 40\n            })')
if k=='hist': m(P,'if frame >= from {','if frame > from {')
if k=='uniform': m(P,'                && alike(core.last_dir)\n','')
if k=='today': m('analysis/batch.rs','        if !plan.in_bit_slices {\n            self.materialize_all_twins();','        if !plan.in_bit_slices {\n            self.leave_bit_slices();')
