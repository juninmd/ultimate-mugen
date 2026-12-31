use crate::chardef::{CharDef, Controller, PalKey};
use crate::expr::{truthy, Host, Node};
use crate::matchs::Match;
use crate::triggers::Ctx;
use std::cell::Cell;
use std::sync::Arc;

pub type Recolor = (PalKey, PalKey);

const ALWAYS_RUNNING: [i32; 4] = [-4, -3, -2, -1];

pub(crate) fn recolor(worn: &mut Vec<Recolor>, source: PalKey, dest: PalKey) {
    worn.retain(|(from, _)| *from != source);
    if dest.0 >= 0 && dest != source {
        worn.push((source, dest));
    }
}

struct Pretending<'a, 'b> {
    ctx: Ctx<'a>,
    form: Option<u8>,
    asked: &'b Cell<bool>,
}

impl Pretending<'_, '_> {
    fn known(&self, name: &str) -> Option<f64> {
        match name {
            "form" => self.form.map(|form| {
                self.asked.set(true);
                f64::from(form)
            }),
            "random" | "randomrange" => Some(0.0),
            _ => None,
        }
    }
}

impl Host for Pretending<'_, '_> {
    fn trigger(&self, name: &str, args: &[Node], comp: Option<char>, raw: Option<&str>) -> f64 {
        self.known(name)
            .unwrap_or_else(|| self.ctx.trigger(name, args, comp, raw))
    }

    fn trigger0(&self, name: &str, comp: Option<char>, raw: Option<&str>) -> f64 {
        self.known(name)
            .unwrap_or_else(|| self.ctx.trigger0(name, comp, raw))
    }

    fn redirect(&self, kind: &str, arg: Option<f64>) -> Option<Self> {
        let ctx = self.ctx.redirect(kind, arg)?;
        let form = self.form.filter(|_| ctx.i == self.ctx.i);
        Some(Pretending {
            ctx,
            form,
            asked: self.asked,
        })
    }

    fn cmpstr(&self, name: &str, neg: bool, values: &[String]) -> bool {
        self.ctx.cmpstr(name, neg, values)
    }

    fn special(&self, name: &str, op: &str, a: f64, op2: Option<&str>, b: Option<f64>) -> bool {
        self.ctx.special(name, op, a, op2, b)
    }

    fn assign(&self, _: &str, _: i32, v: f64) -> f64 {
        v
    }
}

fn fires(controller: &Controller, host: &Pretending) -> bool {
    let all = |group: &[crate::expr::Expr]| group.iter().all(|e| truthy(e.eval(host)));
    host.asked.set(false);
    all(&controller.trigger_all)
        && controller.triggers.iter().any(|group| all(group))
        && host.asked.get()
}

fn key(controller: &Controller, name: &str, host: &Pretending) -> PalKey {
    let number = |i: usize| {
        controller
            .param(name)
            .and_then(|param| param.exprs.get(i))
            .map_or(1, |e| e.eval(host) as i32)
    };
    (number(0), number(1))
}

impl Match {
    pub fn costume_of_form(&self, i: usize, form: u8) -> Arc<CharDef> {
        let base = &self.fighters[i].base_def;
        let own = (form as usize)
            .checked_sub(1)
            .and_then(|index| base.forms.get(index))
            .and_then(|info| info.target.clone());
        own.unwrap_or_else(|| base.clone())
    }

    pub fn colors_of_form(&self, i: usize, form: u8) -> Vec<Recolor> {
        let f = &self.fighters[i];
        if form == f.form {
            return f.remap.clone();
        }
        let def = self.costume_of_form(i, form);
        let mut worn = if Arc::ptr_eq(&def, &f.def) {
            f.remap.clone()
        } else {
            vec![]
        };
        let asked = Cell::new(false);
        let host = Pretending {
            ctx: Ctx::new(self, i),
            form: Some(f.script_form_as(form)),
            asked: &asked,
        };
        let always = ALWAYS_RUNNING
            .iter()
            .filter_map(|state| def.states.get(state))
            .flat_map(|state| &state.controllers);
        for controller in always.filter(|controller| controller.kind == "remappal") {
            if fires(controller, &host) {
                recolor(
                    &mut worn,
                    key(controller, "source", &host),
                    key(controller, "dest", &host),
                );
            }
        }
        worn
    }
}
