//! Relatório do gate: modelo de dados, JSON e saída humana localizada.

use crate::json::Json;
use crate::lang::{tr, Lang};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pass,
    Fail,
    Skip,
    Warn,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail => "fail",
            Status::Skip => "skip",
            Status::Warn => "warn",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Status::Pass => tr(lang, "OK", "OK", "OK"),
            Status::Fail => tr(lang, "FALHOU", "FAILED", "FALLÓ"),
            Status::Skip => tr(lang, "não executado", "not run", "no ejecutado"),
            Status::Warn => tr(lang, "atenção", "warning", "atención"),
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Status::Pass => "✓",
            Status::Fail => "✗",
            Status::Skip => "–",
            Status::Warn => "⚠",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub detail: String,
    pub output: String,
}

impl Stage {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        status: Status,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            status,
            detail: detail.into(),
            output: String::new(),
        }
    }

    pub fn with_output(mut self, output: impl Into<String>) -> Self {
        self.output = output.into();
        self
    }
}

#[derive(Clone, Debug)]
pub struct GateReport {
    pub project_name: String,
    pub root: String,
    pub passed: bool,
    pub duration_ms: u128,
    pub stages: Vec<Stage>,
    pub spec_ids: Vec<String>,
    pub test_files: Vec<String>,
    pub lang: Lang,
}

impl GateReport {
    pub fn to_json(&self) -> Json {
        let stages: Vec<Json> = self
            .stages
            .iter()
            .map(|stage| {
                Json::obj(vec![
                    ("id", Json::str(stage.id.clone())),
                    ("title", Json::str(stage.title.clone())),
                    ("status", Json::str(stage.status.as_str())),
                    ("label", Json::str(stage.status.label(self.lang))),
                    ("detail", Json::str(stage.detail.clone())),
                    ("output", Json::str(stage.output.clone())),
                ])
            })
            .collect();

        Json::obj(vec![
            ("project_name", Json::str(self.project_name.clone())),
            ("root", Json::str(self.root.clone())),
            ("passed", Json::Bool(self.passed)),
            ("duration_ms", Json::Num(self.duration_ms as f64)),
            ("lang", Json::str(self.lang.code())),
            ("stages", Json::Arr(stages)),
            (
                "spec_ids",
                Json::Arr(self.spec_ids.iter().cloned().map(Json::Str).collect()),
            ),
            (
                "test_files",
                Json::Arr(self.test_files.iter().cloned().map(Json::Str).collect()),
            ),
        ])
    }

    pub fn to_human(&self) -> String {
        let lang = self.lang;
        let mut out = String::new();
        let result = if self.passed {
            tr(lang, "PRONTO", "READY", "LISTO")
        } else {
            tr(lang, "AINDA NÃO", "NOT YET", "AÚN NO")
        };
        out.push_str(&format!(
            "webuild gate — {}  [{} · {} ms]\n\n",
            self.project_name, result, self.duration_ms
        ));
        for stage in &self.stages {
            out.push_str(&format!(
                "{} {} — {}\n",
                stage.status.symbol(),
                stage.title,
                stage.status.label(lang)
            ));
            for line in stage.detail.lines() {
                if !line.trim().is_empty() {
                    out.push_str(&format!("   {}\n", line.trim_end()));
                }
            }
            if stage.status == Status::Fail && !stage.output.trim().is_empty() {
                out.push_str(tr(
                    lang,
                    "\n   --- saída ---\n",
                    "\n   --- output ---\n",
                    "\n   --- salida ---\n",
                ));
                for line in stage.output.lines().take(80) {
                    out.push_str(&format!("   {}\n", line));
                }
                out.push('\n');
            }
        }
        out.push('\n');
        if self.passed {
            out.push_str(tr(
                lang,
                "Resultado: passou no gate. Pode propor a mudança.\n",
                "Result: gate passed. You can propose the change.\n",
                "Resultado: aprobó el gate. Puedes proponer el cambio.\n",
            ));
        } else {
            out.push_str(tr(
                lang,
                "Resultado: corrija os itens ✗ acima e rode o gate de novo.\n",
                "Result: fix the ✗ items above and run the gate again.\n",
                "Resultado: corrige los ítems ✗ de arriba y ejecuta el gate de nuevo.\n",
            ));
            out.push_str(tr(
                lang,
                "Se estiver perdido, rode `webuild explain` para ver o mapa do projeto.\n",
                "If lost, run `webuild explain` to see the project map.\n",
                "Si te pierdes, ejecuta `webuild explain` para ver el mapa del proyecto.\n",
            ));
        }
        out
    }
}
