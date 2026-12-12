use prion_ir::{BlockId, Exit, Function, Local, LocalId, Place, Program, Rvalue, Stmt, Value};
use std::collections::{BTreeMap, BTreeSet};


fn 后继(f: &Function, b: usize) -> Vec<BlockId> {
    match &f.blocks[b].exit {
        Exit::Branch { targets, .. } => targets.iter().map(|s| s.target).collect(),
        _ => Vec::new(),
    }
}


fn 前驱表(f: &Function) -> Vec<Vec<BlockId>> {
    let mut ps: Vec<Vec<BlockId>> = vec![Vec::new(); f.blocks.len()];
    for i in 0..f.blocks.len() {
        for t in 后继(f, i) {
            if (t as usize) < ps.len() {
                ps[t as usize].push(i as BlockId);
            }
        }
    }
    ps
}


fn 前序(f: &Function) -> Vec<BlockId> {
    let n = f.blocks.len();
    let mut 见 = vec![false; n];
    let mut 出 = Vec::new();
    if n == 0 {
        return 出;
    }
    let mut 栈 = vec![0usize];
    while let Some(b) = 栈.pop() {
        if b >= n || 见[b] {
            continue;
        }
        见[b] = true;
        出.push(b as BlockId);
        let mut 孩 = 后继(f, b);
        孩.reverse();
        for c in 孩 {
            if (c as usize) < n && !见[c as usize] {
                栈.push(c as usize);
            }
        }
    }
    出
}


fn 是标量(t: &str) -> bool {
    matches!(t, "int" | "float" | "bool")
}


fn 新局部(f: &mut Function, 名: String, ty: prion_ir::Ty) -> LocalId {
    let id = f.locals.len() as LocalId;
    f.locals.push(Local {
        name: Some(名),
        ty,
        is_param: false,
        bare_ok: false,
        line: 0,
        col: 0,
        loop_local: false,
        fn_owned: false,
        obj: None,
    });
    id
}


fn 改值<F: FnMut(LocalId) -> LocalId>(v: &mut Value, g: &mut F) {
    if let Value::Local(id) = v {
        *id = g(*id);
    }
}


fn 改位<F: FnMut(LocalId) -> LocalId>(p: &mut Place, g: &mut F) {
    p.base = g(p.base);
}


fn 改右值<F: FnMut(LocalId) -> LocalId>(r: &mut Rvalue, g: &mut F) {
    match r {
        Rvalue::Use(p) | Rvalue::Ref(p) => 改位(p, g),
        Rvalue::Const(v) => 改值(v, g),
        Rvalue::BinOp { lhs, rhs, .. } => {
            改值(lhs, g);
            改值(rhs, g);
        }
        Rvalue::Call { args, .. } | Rvalue::CallIndirect { args, .. } => {
            for a in args {
                改值(a, g);
            }
        }
        Rvalue::ListLit { elems } => {
            for e in elems {
                改值(e, g);
            }
        }
        Rvalue::ListGet { list, index } => {
            改值(list, g);
            改值(index, g);
        }
        Rvalue::MapLit { pairs } => {
            for (_, v) in pairs {
                改值(v, g);
            }
        }
        Rvalue::MapGet { map, key } => {
            改值(map, g);
            改值(key, g);
        }
        Rvalue::VariantLit { args, .. } => {
            for a in args {
                改值(a, g);
            }
        }
        Rvalue::VariantTag(v) => 改值(v, g),
        Rvalue::VariantGet { value, .. } => 改值(value, g),
        Rvalue::CtxArray { args } => {
            for a in args {
                改值(a, g);
            }
        }
        Rvalue::CtxGet { ctx, .. } => *ctx = g(*ctx),
        Rvalue::FnRef { .. } => {}
    }
}


fn 改语句<F: FnMut(LocalId) -> LocalId>(s: &mut Stmt, g: &mut F) {
    match s {
        Stmt::Assign { lhs, rhs } | Stmt::AssignRelease { lhs, rhs } => {
            改右值(rhs, g);
            if !lhs.proj.is_empty() {
                改位(lhs, g);
            }
        }
        Stmt::Call { args, .. } => {
            for a in args {
                改值(a, g);
            }
        }
        Stmt::ListSet { list, index, value } => {
            改值(list, g);
            改值(index, g);
            改值(value, g);
        }
        Stmt::MapSet { map, key, value } => {
            改值(map, g);
            改值(key, g);
            改值(value, g);
        }
        Stmt::AccessBegin(p) | Stmt::AccessEnd(p) => 改位(p, g),
        Stmt::Assert { cond, .. } => 改值(cond, g),
        Stmt::Asm(form) => {
            for (_, v) in &mut form.ins {
                改值(v, g);
            }
        }
        Stmt::Alloc { .. } | Stmt::Bind { .. } | Stmt::Drop { .. } | Stmt::DropVar { .. } => {}
    }
}


fn 改出口<F: FnMut(LocalId) -> LocalId>(e: &mut Exit, g: &mut F) {
    match e {
        Exit::Return(Some(v)) => 改值(v, g),
        Exit::Branch { cond, .. } => 改值(cond, g),
        _ => {}
    }
}


fn 待版本化(f: &Function) -> BTreeSet<LocalId> {
    let n = f.locals.len();
    let mut 写数 = vec![0usize; n];
    let mut 取址: BTreeSet<LocalId> = BTreeSet::new();
    let mut 绑对象: BTreeSet<LocalId> = BTreeSet::new();
    for b in &f.blocks {
        for s in &b.stmts {
            if let Stmt::Assign { lhs, rhs } = s {
                if lhs.proj.is_empty() && (lhs.base as usize) < n {
                    写数[lhs.base as usize] += 1;
                }
                if let Rvalue::Ref(p) = rhs {
                    取址.insert(p.base);
                }
            }
            if let Stmt::Bind { var, .. } = s {
                绑对象.insert(*var);
            }
        }
    }
    let mut 出 = BTreeSet::new();
    for (i, l) in f.locals.iter().enumerate() {
        if 写数[i] < 2 {
            continue;
        }
        if l.is_param || !是标量(&l.ty.0) || 取址.contains(&(i as LocalId)) {
            continue;
        }
        if 绑对象.contains(&(i as LocalId)) {
            continue;
        }
        if l.name.as_deref().map(|x| x.contains('#')).unwrap_or(false) {
            continue;
        }
        出.insert(i as LocalId);
    }
    出
}


fn 补实参(f: &mut Function, 从: BlockId, 到: BlockId, 值: Value) {
    if let Exit::Branch { targets, .. } = &mut f.blocks[从 as usize].exit {
        for s in targets.iter_mut() {
            if s.target == 到 {
                s.args.push(值.clone());
            }
        }
    }
}


fn 空语句() -> Stmt {
    Stmt::Assign {
        lhs: Place::local(0),
        rhs: Rvalue::Const(Value::Int(0)),
    }
}


struct 构造器<'a> {
    f: &'a mut Function,
    前: Vec<Vec<BlockId>>,
    当前: Vec<BTreeMap<LocalId, LocalId>>,
    改: &'a BTreeSet<LocalId>,
    待填: Vec<(BlockId, LocalId)>,
    正在: Vec<BTreeSet<LocalId>>,
    计数: usize,
}

impl<'a> 构造器<'a> {
    fn 新版本(&mut self, 变量: LocalId) -> LocalId {
        let ty = self.f.locals[变量 as usize].ty.clone();
        let 名 = self.f.locals[变量 as usize].name.clone().unwrap_or_default();
        self.计数 += 1;
        新局部(self.f, format!("{}$v{}", 名, self.计数), ty)
    }

    fn 建φ(&mut self, 块: BlockId, 变量: LocalId) -> LocalId {
        let ty = self.f.locals[变量 as usize].ty.clone();
        let 名 = self.f.locals[变量 as usize].name.clone().unwrap_or_default();
        self.计数 += 1;
        let phi = 新局部(self.f, format!("{}$φ{}", 名, self.计数), ty.clone());
        self.f.blocks[块 as usize].params.push((phi, ty));
        self.当前[块 as usize].insert(变量, phi);
        self.待填.push((块, 变量));
        phi
    }

    fn 读(&mut self, 块: BlockId, 变量: LocalId) -> LocalId {
        if let Some(&v) = self.当前[块 as usize].get(&变量) {
            return v;
        }
        let 前 = self.前[块 as usize].clone();
        if 前.is_empty() {
            return 变量;
        }
        if 前.len() == 1 {
            if !self.正在[块 as usize].insert(变量) {
                return 变量;
            }
            let v = self.读(前[0], 变量);
            self.正在[块 as usize].remove(&变量);
            self.当前[块 as usize].insert(变量, v);
            return v;
        }
        self.建φ(块, 变量)
    }

    fn 处理块(&mut self, 块: BlockId) {
        let 改 = self.改;
        let 长 = self.f.blocks[块 as usize].stmts.len();
        for si in 0..长 {
            let mut s = std::mem::replace(&mut self.f.blocks[块 as usize].stmts[si], 空语句());
            let 原写 = match &s {
                Stmt::Assign { lhs, .. } | Stmt::AssignRelease { lhs, .. }
                    if lhs.proj.is_empty() && 改.contains(&lhs.base) =>
                {
                    Some(lhs.base)
                }
                _ => None,
            };
            改语句(&mut s, &mut |id: LocalId| {
                if 改.contains(&id) {
                    self.读(块, id)
                } else {
                    id
                }
            });
            if let Some(v) = 原写 {
                let 新 = self.新版本(v);
                match &mut s {
                    Stmt::Assign { lhs, .. } | Stmt::AssignRelease { lhs, .. } => lhs.base = 新,
                    _ => {}
                }
                self.当前[块 as usize].insert(v, 新);
            }
            self.f.blocks[块 as usize].stmts[si] = s;
        }
        let mut e = std::mem::replace(&mut self.f.blocks[块 as usize].exit, Exit::Return(None));
        改出口(&mut e, &mut |id: LocalId| {
            if 改.contains(&id) {
                self.读(块, id)
            } else {
                id
            }
        });
        self.f.blocks[块 as usize].exit = e;
    }

    fn 跑(&mut self) {
        let 序 = 前序(self.f);
        for 块 in 序 {
            self.处理块(块);
        }
        let mut i = 0;
        while i < self.待填.len() {
            let (块, 变量) = self.待填[i];
            i += 1;
            let 前 = self.前[块 as usize].clone();
            for p in 前 {
                let v = self.读(p, 变量);
                补实参(self.f, p, 块, Value::Local(v));
            }
        }
    }
}


fn 构造(f: &mut Function) {
    if f.blocks.is_empty() {
        return;
    }
    let 改 = 待版本化(f);
    if 改.is_empty() {
        return;
    }
    if f.blocks.iter().any(|b| !b.params.is_empty()) {
        return;
    }
    let 前 = 前驱表(f);
    let n = f.blocks.len();
    let mut 器 = 构造器 {
        f,
        前,
        当前: vec![BTreeMap::new(); n],
        改: &改,
        待填: Vec::new(),
        正在: vec![BTreeSet::new(); n],
        计数: 0,
    };
    器.跑();
}


fn 消除平凡φ(f: &mut Function) {
    let mut 轮 = 0;
    loop {
        轮 += 1;
        if 轮 > 200 {
            break;
        }
        let mut 动了 = false;
        for bi in 0..f.blocks.len() {
            let 参 = f.blocks[bi].params.clone();
            for (k, (pid, _)) in 参.iter().enumerate() {
                if k >= f.blocks[bi].params.len() {
                    break;
                }
                let 前 = 前驱表(f);
                let mut 值: Option<LocalId> = None;
                let mut 可消 = true;
                let mut 边数 = 0;
                for p in &前[bi] {
                    let mut 找: Option<Value> = None;
                    if let Exit::Branch { targets, .. } = &f.blocks[*p as usize].exit {
                        for s in targets {
                            if s.target as usize == bi {
                                找 = s.args.get(k).cloned();
                            }
                        }
                    }
                    match 找 {
                        Some(Value::Local(x)) => {
                            if x == *pid {
                                可消 = false;
                                break;
                            }
                            match 值 {
                                None => 值 = Some(x),
                                Some(y) if y == x => {}
                                _ => {
                                    可消 = false;
                                    break;
                                }
                            }
                        }
                        _ => {
                            可消 = false;
                            break;
                        }
                    }
                    边数 += 1;
                }
                if !可消 || 边数 == 0 {
                    continue;
                }
                let Some(目标) = 值 else { continue };
                let mut 版: BTreeMap<LocalId, LocalId> = BTreeMap::new();
                版.insert(*pid, 目标);
                let mut 映 = |id: LocalId| 版.get(&id).copied().unwrap_or(id);
                for b in &mut f.blocks {
                    for s in &mut b.stmts {
                        改语句(s, &mut 映);
                    }
                    match &mut b.exit {
                        Exit::Return(Some(v)) => 改值(v, &mut 映),
                        Exit::Branch { cond, targets } => {
                            改值(cond, &mut 映);
                            for s in targets {
                                for a in &mut s.args {
                                    改值(a, &mut 映);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                f.blocks[bi].params.remove(k);
                for p in &前[bi] {
                    if let Exit::Branch { targets, .. } = &mut f.blocks[*p as usize].exit {
                        for s in targets.iter_mut() {
                            if s.target as usize == bi && k < s.args.len() {
                                s.args.remove(k);
                            }
                        }
                    }
                }
                动了 = true;
                break;
            }
        }
        if !动了 {
            break;
        }
    }
}


fn 走值<F: FnMut(&mut LocalId)>(v: &mut Value, g: &mut F) {
    if let Value::Local(id) = v {
        g(id);
    }
}


fn 走位<F: FnMut(&mut LocalId)>(p: &mut Place, g: &mut F) {
    g(&mut p.base);
}


fn 走右值<F: FnMut(&mut LocalId)>(r: &mut Rvalue, g: &mut F) {
    match r {
        Rvalue::Use(p) | Rvalue::Ref(p) => 走位(p, g),
        Rvalue::Const(v) => 走值(v, g),
        Rvalue::BinOp { lhs, rhs, .. } => {
            走值(lhs, g);
            走值(rhs, g);
        }
        Rvalue::Call { args, .. } | Rvalue::CallIndirect { args, .. } => {
            for a in args {
                走值(a, g);
            }
        }
        Rvalue::ListLit { elems } => {
            for e in elems {
                走值(e, g);
            }
        }
        Rvalue::ListGet { list, index } => {
            走值(list, g);
            走值(index, g);
        }
        Rvalue::MapLit { pairs } => {
            for (_, v) in pairs {
                走值(v, g);
            }
        }
        Rvalue::MapGet { map, key } => {
            走值(map, g);
            走值(key, g);
        }
        Rvalue::VariantLit { args, .. } => {
            for a in args {
                走值(a, g);
            }
        }
        Rvalue::VariantTag(v) => 走值(v, g),
        Rvalue::VariantGet { value, .. } => 走值(value, g),
        Rvalue::CtxArray { args } => {
            for a in args {
                走值(a, g);
            }
        }
        Rvalue::CtxGet { ctx, .. } => g(ctx),
        Rvalue::FnRef { .. } => {}
    }
}


fn 走语句<F: FnMut(&mut LocalId)>(s: &mut Stmt, g: &mut F) {
    match s {
        Stmt::Assign { lhs, rhs } | Stmt::AssignRelease { lhs, rhs } => {
            走位(lhs, g);
            走右值(rhs, g);
        }
        Stmt::Call { args, .. } => {
            for a in args {
                走值(a, g);
            }
        }
        Stmt::Bind { var, .. } => g(var),
        Stmt::ListSet { list, index, value } => {
            走值(list, g);
            走值(index, g);
            走值(value, g);
        }
        Stmt::MapSet { map, key, value } => {
            走值(map, g);
            走值(key, g);
            走值(value, g);
        }
        Stmt::AccessBegin(p) | Stmt::AccessEnd(p) => 走位(p, g),
        Stmt::Assert { cond, .. } => 走值(cond, g),
        Stmt::Asm(form) => {
            for (_, v, _) in &mut form.outs {
                g(v);
            }
            for (_, v) in &mut form.ins {
                走值(v, g);
            }
        }
        Stmt::Alloc { .. } | Stmt::Drop { .. } | Stmt::DropVar { .. } => {}
    }
}


fn 走出口<F: FnMut(&mut LocalId)>(e: &mut Exit, g: &mut F) {
    match e {
        Exit::Return(Some(v)) => 走值(v, g),
        Exit::Branch { cond, targets } => {
            走值(cond, g);
            for s in targets {
                for a in &mut s.args {
                    走值(a, g);
                }
            }
        }
        _ => {}
    }
}


fn 清死局部(f: &mut Function) {
    let n = f.locals.len();
    if n == 0 {
        return;
    }
    let mut 用 = vec![false; n];
    for b in &mut f.blocks {
        for (pid, _) in &mut b.params {
            if (*pid as usize) < n {
                用[*pid as usize] = true;
            }
        }
        for s in &mut b.stmts {
            走语句(s, &mut |id: &mut LocalId| {
                if (*id as usize) < n {
                    用[*id as usize] = true;
                }
            });
        }
        走出口(&mut b.exit, &mut |id: &mut LocalId| {
            if (*id as usize) < n {
                用[*id as usize] = true;
            }
        });
    }
    for (i, l) in f.locals.iter().enumerate() {
        if l.is_param || l.obj.is_some() || l.fn_owned {
            用[i] = true;
        }
    }
    let mut 映 = vec![0 as LocalId; n];
    let mut 新表: Vec<Local> = Vec::new();
    for i in 0..n {
        if 用[i] {
            映[i] = 新表.len() as LocalId;
            新表.push(f.locals[i].clone());
        }
    }
    if 新表.len() == n {
        return;
    }
    f.locals = 新表;
    for b in &mut f.blocks {
        for (pid, _) in &mut b.params {
            *pid = 映[*pid as usize];
        }
        for s in &mut b.stmts {
            走语句(s, &mut |id: &mut LocalId| {
                *id = 映[*id as usize];
            });
        }
        走出口(&mut b.exit, &mut |id: &mut LocalId| {
            *id = 映[*id as usize];
        });
    }
}


pub fn run(p: &mut Program) {
    for f in &mut p.functions {
        构造(f);
        消除平凡φ(f);
        清死局部(f);
    }
}
