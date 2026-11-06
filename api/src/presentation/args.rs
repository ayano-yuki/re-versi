pub(super) struct Options {
    pub max_states: usize,
}

pub(super) fn parse() -> Result<Option<Options>, String> {
    let mut max_states = 500_000;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "使い方: othello-sequence [--max-states N] < target.json\n\
                     入力: {{\"N\": 4, \"board\": [\"nbnn\", \"nbbn\", \"nbwn\", \"nnnn\"]}}\n\
                     盤面文字: n 空き / b 黒 / w 白\n\
                     Nは4以上の偶数。中央4石・黒番開始。パスも1手と数えます。\n\
                     --max-states: 盤面登録と制約競合の合計上限（既定: 500000）"
                );
                return Ok(None);
            }
            "--max-states" => {
                max_states = args
                    .next()
                    .ok_or("--max-states に整数を指定してください")?
                    .parse::<usize>()
                    .map_err(|_| "--max-states に正の整数を指定してください")?;
            }
            _ => return Err(format!("不明な引数です: {arg}")),
        }
    }
    Ok(Some(Options { max_states }))
}
