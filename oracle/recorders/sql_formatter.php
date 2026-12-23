<?php
// Records what doctrine/sql-formatter does with SQL that upstream's tests
// leave open, for the Rust port: tests/data/sql_formatter.json.
//
//   scripts/record.sh
//
// Strings are hex (the SQL may hold any bytes). Each input is drawn with
// mt_rand() from pieces that are at the edges of the tokenizer's regular
// expression, after some fixed ones. "tokens" is each token's type and
// length; "error" is what format() throws. The last inputs hold each
// character of the HTML 4.01 entity table.

declare(strict_types=1);

$root = dirname(__DIR__, 2) . '/upstream/doctrine/sql-formatter/src';
foreach (['Token', 'Cursor', 'Highlighter', 'NullHighlighter', 'CliHighlighter', 'HtmlHighlighter', 'Tokenizer', 'SqlFormatter'] as $class) {
    require "$root/$class.php";
}

use Doctrine\SqlFormatter\CliHighlighter;
use Doctrine\SqlFormatter\HtmlHighlighter;
use Doctrine\SqlFormatter\NullHighlighter;
use Doctrine\SqlFormatter\SqlFormatter;
use Doctrine\SqlFormatter\Tokenizer;

$inputs = [
    '', ' ', "\n", 'x END', 'END', 'END END', 'CASE END', 'ELSE 1', 'x WHEN 1', ')', '())', '(', '((',
    'select 1 end end', "`a`", "`a`\n", "`a` \n", "'a'\n", "'a\\", "'a\\'", '[a]]b] c', "[a]\n", '"a""b"c', '"a',
    '1.5', '1.5x', '1.x', '1x', '1"\'`', "1'a'", '1`', '0x1F', '0b01', '1.2.3', '-1', '1 - 1', '1 -1', '(-1)', '= - 1',
    '@a.b$c', '@`a b`', ':\'x\'', '@"a', '@', ': a', '::int', 'a::int', ':a:b', 'a ~* b', 'a ~ b', 'a~*b', '~',
    'CHARACTER SET x', 'a CHARACTER SET x', "a CHARACTER\tSET\nx", 'a CHARACTER  SET x', 'a CHARACTER SETx', 'a CHARACTER SET',
    'a.from b', 'a. from b', 'a.count(b)', 'a.count (b)', 'count', 'count (1)', "count\n\n(1)", 'countx(1)', 'from_x',
    "group \n by x", 'groupby', 'group', "left  outer\tjoin x", 'left x', 'union all x', 'union allx', 'union',
    'order by a, b limit 10, 20, 30', 'limit x, y', 'limit 1 offset 2, 3',
    'loop a end loop', 'x loop a end loop; b', 'begin a; b; end; c', 'case when a then b else c end, d',
    "a -- b\nc", "a /* b\n c */ d", '/* a', '/*/ a */b', '/**/a', '#a', '#>a', '--', "a#b\n", "select (/* a\nb */ c)",
    'f(aaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbb, cccccccccccccccc, dddddddddddddddd) x',
    'f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,b)', 'f (a, b)', 'a.b.c', "\x00", "a\x0Bb\x0Cc", "\xE9 \xC3\xA9", "'\xE9'", "'\xF0\x9F\x98'x",
];

$pieces = [
    'select', 'from', 'where', 'group by', "order\n by", 'left join', 'left  outer join', 'union', 'union all', 'limit',
    'and', 'or', 'set', 'character', 'values', 'case', 'when', 'then', 'else', 'end', 'begin', 'loop', 'count', 'now', 'as',
    'a', 'b1', '_c', 'A', 'x', '1', '12', '1.5', '0x1F', '.', ',', ';', '(', '(', ')', ')', '=', '<', '>', '-', '--', '/', '*',
    '/*', '*/', '#', ':', '@', '~', '!', '|', "'", '"', '`', '[', ']', '\\', '$', '{', ' ', ' ', ' ', ' ', ' ', ' ', ' ', "\n", "\t",
    "\xC3\xA9", "\xE9", "\xE2\x82\xAC", "'a b'", '`c d`', '"e"', '[f]', ' select ', ' ( ', ' ) ', ' , ', ' end ', ' case ',
];
mt_srand(20261223);
for ($i = 0; $i < 450; $i++) {
    $input = '';
    // A third has a space between the pieces, so that they stay words
    $space = $i % 3 === 0 ? '' : ' ';
    for ($j = mt_rand(1, 24); $j > 0; $j--) {
        $input .= $pieces[mt_rand(0, count($pieces) - 1)] . $space;
    }
    $inputs[] = $input;
}

foreach (array_chunk(array_keys(get_html_translation_table(HTML_ENTITIES, ENT_COMPAT | ENT_HTML401, 'UTF-8')), 32) as $characters) {
    $inputs[] = '[' . implode($characters);
}

$format = static function (SqlFormatter $formatter, string $sql, string ...$indent): array {
    try {
        return ['result' => bin2hex($formatter->format($sql, ...$indent))];
    } catch (Throwable $e) {
        return ['error' => [$e::class, $e->getMessage()]];
    }
};

$cases = [];
foreach ($inputs as $sql) {
    $tokens = [];
    $cursor = (new Tokenizer())->tokenize($sql);
    while ($token = $cursor->next()) {
        $tokens[] = [$token->type(), strlen($token->value())];
    }
    $null = new SqlFormatter(new NullHighlighter());
    $html = new SqlFormatter(new HtmlHighlighter());
    $cases[] = [
        'sql' => bin2hex($sql),
        'tokens' => $tokens,
        'format' => $format($null, $sql),
        'indent' => $format($null, $sql, '    '),
        'html' => $format($html, $sql),
        'cli' => $format(new SqlFormatter(new CliHighlighter()), $sql),
        'highlight' => bin2hex($html->highlight($sql)),
        'compress' => bin2hex($null->compress($sql)),
    ];
}

echo "[\n", implode(",\n", array_map(static fn (array $case): string => json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), $cases)), "\n]\n";
