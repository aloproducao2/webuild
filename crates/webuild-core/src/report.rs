//! Relatório do gate: modelo de dados, JSON e saída humana em português.

use crate::json::Json;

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

    pub fn label_pt(self) -> &'static str {
        match self {
            Status::Pass => "OK",
            Status::Fail => "FALHOU",
            Status::Skip => "não executado",
            Status::Warn => "atenção",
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
}

impl GateReport {
    pub fn to_json(&self) -> Json {
        let stages: Vec<Json> = self
            .stages
            .iter()
            .map(|s| {
                Json::obj(vec![
                    ("id", Json::str(s.id.clone())),
                    ("title", Json::str(s.title.clone())),
                    ("status", Json::str(s.status.as_str())),
                    ("label", Json::str(s.status.label_pt())),
                    ("detail", Json::str(s.detail.clone())),
                    ("output", Json::str(s.output.clone())),
                ])
            })
            .collect();

        Json::obj(vec![
            ("project_name", Json::str(self.project_name.clone())),
            ("root", Json::str(self.root.clone())),
            ("passed", Json::Bool(self.passed)),
            ("duration_ms", Json::Num(self.duration_ms as f64)),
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
        let mut out = String::new();
        let result = if self.passed { "PRONTO" } else { "AINDA NÃO" };
        out.push_str(&format!(
            "webuild gate — {}  [{} em {} ms]\n\n",
            self.project_name, result, self.duration_ms
        ));
        for stage in &self.stages {
            out.push_str(&format!(
                "{} {} — {}\n",
                stage.status.symbol(),
                stage.title,
                stage.status.label_pt()
            ));
            for line in stage.detail.lines() {
                if !line.trim().is_empty() {
                    out.push_str(&format!("   {}\n", line.trim_end()));
                }
            }
            if stage.status == Status::Fail && !stage.output.trim().is_empty() {
                out.push_str("\n   --- saída ---\n");
                for line in stage.output.lines().take(80) {
                    out.push_str(&format!("   {}\n", line));
                }
                out.push('\n');
            }
        }
        out.push('\n');
        if self.passed {
            out.push_str("Resultado: passou no gate. Pode propor a mudança.\n");
        } else {
            out.push_str(
                "Resultado: corrija os itens ✗ acima e rode o gate de novo.\n\
                 Se estiver perdido, rode `webuild explain` para ver o mapa do projeto.\n",
            );
        }
        out
    }
}
