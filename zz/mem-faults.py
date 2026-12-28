N='crates/seizurecheck-core/src/analysis.rs'
# mem-faults.py N FILE-ROOT: plants fault N of the memory change of the first pass, once each.
import sys
n=int(sys.argv[1]); C='crates/seizurecheck-core/src/'
S,A,T=C+'pattern/scan.rs',C+'analysis/pattern_async.rs',C+'flash/tier.rs'
F={
1:('lists never dropped',S,'(self.rm_q.edge_list_bytes() > kept).then(','(self.rm_q.edge_list_bytes() / 4096 > kept).then('),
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
15:('a worker that finds no work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',0),
16:('a worker that ran out of work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',1),
17:('a helper that finds no work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',2),
18:('a helper that ran out of work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',3),
19:('the calling thread keeps its lists',A,'drop(self.caller_scratch.go_idle(self.shared.edge_lists_kept));','self.caller_scratch.prescan.trim_cold();'),
20:('chains stay when frames come one by one',N,'        drop_idle_chains(\n            [&mut self.pattern_staging, &mut staging_aux],\n            1,\n            &self.bands,\n        );\n','        let _ = drop_idle_chains;\n'),
21:('chains stay when frames come in groups',N,'    drop_idle_chains([pattern_staging, &mut staging_aux], frames, bands);\n','    let _ = frames;\n'),
22:('a group counts as one frame',N,'    drop_idle_chains([pattern_staging, &mut staging_aux], frames, bands);\n','    drop_idle_chains([pattern_staging, &mut staging_aux], frames.min(1), bands);\n'),
23:('the second set stays when frames come in groups',N,'    drop_idle_chains([pattern_staging, &mut staging_aux], frames, bands);\n','    drop_idle_chains([pattern_staging, &mut Staging::default()], frames, bands);\n'),
24:('the second set stays when frames come one by one',N,'        drop_idle_chains(\n            [&mut self.pattern_staging, &mut staging_aux],\n            1,\n            &self.bands,\n        );\n','        drop_idle_chains(\n            [&mut self.pattern_staging, &mut Staging::default()],\n            1,\n            &self.bands,\n        );\n'),
25:('helpers that wait keep their lists',A,'let waiting = idle.iter_mut().chain(burst_idle);','let _ = burst_idle; let waiting = idle.iter_mut();'),
26:('the calling thread that waits keeps its lists',A,'        lists.extend(self.caller_scratch.lists_after_a_wait(newest));\n',''),
27:('frames that come one by one do not count',A,'        self.drop_lists_of_waiting_workers(job.number);\n',''),
28:('frames that come in groups do not count',A,'            self.bands\n                .spawn(move || drain_burst_worker(&shared, &bands, scratch));\n        }\n        self.drop_lists_of_waiting_workers(newest);\n','            self.bands\n                .spawn(move || drain_burst_worker(&shared, &bands, scratch));\n        }\n        let _ = newest;\n'),
29:('a worker that finds no work drops nobodys lists',A,'_lists = work.wait_with(scratch);','{ scratch.prescan.trim_cold(); work.idle.push(scratch); _lists = None::<()>; }',0),
30:('a worker that ran out of work drops nobodys lists',A,'_lists = work.wait_with(scratch);','{ scratch.prescan.trim_cold(); work.idle.push(scratch); _lists = None::<()>; }',1),
31:('one waiting worker fewer keeps its lists',A,'checked_sub(WAITING_WITH_LISTS + 1)','checked_sub(WAITING_WITH_LISTS)'),
32:('one waiting worker more keeps its lists',A,'checked_sub(WAITING_WITH_LISTS + 1)','checked_sub(WAITING_WITH_LISTS + 2)'),
33:('the worker that waited longest drops its lists',A,'self.idle[behind].prescan','self.idle[behind * 0].prescan'),
34:('a helper that found no work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',0),
35:('a helper that ran out of its work keeps its lists',A,'_lists = scratch.go_idle(shared.edge_lists_kept);','_lists = { scratch.prescan.trim_cold(); None::<()> };',1),
36:('the set of the calling thread is not counted',A,'(max_concurrent + flush_max_burst + 1)','(max_concurrent + flush_max_burst)'),
37:('the sets of the helpers are not counted',A,'(max_concurrent + flush_max_burst + 1)','(max_concurrent + 1)'),
}
name,p,a,b,*k=F[n]; s=open(p).read(); parts=s.split(a); k=k[0] if k else 0
assert len(parts)==(5 if n in (15,16,17,18) else 3 if n in (29,30,34,35) else 2),(name,len(parts))
open(p,'w').write(a.join(parts[:k+1])+b+a.join(parts[k+1:])); print(name)
