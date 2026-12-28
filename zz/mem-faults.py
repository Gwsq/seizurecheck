# mem-faults.py N FILE-ROOT: plants fault N of the memory change of the first pass, once each.
import sys
n=int(sys.argv[1]); C='crates/seizurecheck-core/src/'
S,A,T=C+'pattern/scan.rs',C+'analysis/pattern_async.rs',C+'flash/tier.rs'
F={
1:('lists never dropped',S,'(self.rm_q.edge_list_bytes() > EDGE_LISTS_KEPT_BYTES).then(','(self.rm_q.edge_list_bytes() / 4096 > EDGE_LISTS_KEPT_BYTES).then('),
2:('lists dropped after every frame',A,'scratch.edge_lists_frames >= EDGE_LISTS_FRAMES','scratch.edge_lists_frames >= EDGE_LISTS_FRAMES / 16'),
3:('dropped lists still called valid',S,'''        self.invalidate_rm_q();
        std::mem::take(&mut self.rm_q)
''','''        let mut fresh = super::scan_q::FastRowMajorQ::default();
        let q = &self.rm_q;
        fresh.valid_plane_ptr = q.valid_plane_ptr;
        fresh.valid_plane_is_q = q.valid_plane_is_q;
        fresh.valid_plane_len = q.valid_plane_len;
        fresh.valid_width = q.valid_width;
        fresh.valid_change = q.valid_change;
        fresh.valid_wide_dark = q.valid_wide_dark;
        fresh.valid_has_peer = q.valid_has_peer;
        fresh.valid_peer_dark = q.valid_peer_dark;
        fresh.valid_groups.clone_from(&q.valid_groups);
        std::mem::replace(&mut self.rm_q, fresh)
'''),
4:('undo room never given back',T,'if room > kept {','if room > kept << 20 {'),
5:('undo room given back at once',T,'kept.max(room / 2)','kept'),
6:('a scan does not count',S,'        self.scans += 1;\n',''),
7:('a scan does not start the count again',S,'''            self.scans_seen = scans;
            self.frames_without_scan = 0;
''','''            self.scans_seen = scans;
'''),
8:('chains go one frame late',S,'self.frames_without_scan < CHAINS_IDLE_FRAMES','self.frames_without_scan <= CHAINS_IDLE_FRAMES'),
9:('waiting workers keep their lists',A,'if waited < EDGE_LISTS_FRAMES {','if waited < EDGE_LISTS_FRAMES << 20 {'),
10:('waiting workers lose their lists at once',A,'if waited < EDGE_LISTS_FRAMES {','if waited < 1 {'),
11:('the room that always stays is halved too',T,'kept.max(room / 2)','(2 * used).max(room / 2)'),
12:('lists not invalidated',S,'''        self.invalidate_rm_q();
        std::mem::take(&mut self.rm_q)
''','''        std::mem::take(&mut self.rm_q)
'''),
13:('a search does not end the wait',A,'    scratch.waits_since = None;\n',''),
14:('undo room halves without looking at the need',T,'kept.max(room / 2)','room / 2'),
}
name,p,a,b=F[n]; s=open(p).read(); assert s.count(a)==1,(name,s.count(a)); open(p,'w').write(s.replace(a,b)); print(name)
