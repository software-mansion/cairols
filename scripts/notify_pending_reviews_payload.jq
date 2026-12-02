# Build a Slack Block Kit payload from review-request rows.
#
# Input (stdin): JSON array of rows produced by notify_pending_reviews.sh, one
# entry per (reviewer, PR) pair, with shape:
#   { repo, reviewer, reviewer_type, title, url, number, waiting_s, additions, deletions, author, category }
#
# Output: a single JSON object suitable for posting to a Slack webhook.

def humanize:
  if . == null then "?"
  elif . < 60 then "\(.)s"
  elif . < 3600 then "\(. / 60 | floor)m"
  elif . < 86400 then "\(. / 3600 | floor)h"
  else "\(. / 86400 | floor)d"
  end;

# Age dot: green < 2d, yellow 2-4d, orange 4-8d, red > 8d.
def age_name:
  if . == null then "grey_question"
  elif . < 172800 then "large_green_circle"
  elif . < 345600 then "large_yellow_circle"
  elif . < 691200 then "large_orange_circle"
  else "red_circle"
  end;

def plural($n; $word):
  "\($n) \($word)\(if $n == 1 then "" else "s" end)";

def rpad($s; $n):
  ($n - ($s | length)) as $p
  | if $p > 0 then $s + (" " * $p) else $s end;

# Short "repo#123" label from the full owner/name repo slug.
def short_ref:
  "\(.repo | split("/") | last)#\(.number)";

# Split a string on backticks and emit one rich_text text element per segment;
# odd-indexed segments are rendered as inline code.
def title_elements:
  split("`")
  | to_entries
  | map(select(.value != ""))
  | map({type: "text", text: .value}
        + (if (.key % 2 == 1) then {style: {code: true}} else {} end));

def header_block($title):
  {type: "header", text: {type: "plain_text", text: $title, emoji: true}};

def reviewer_identity:
  [.reviewer, .reviewer_type];

def reviewer_blocks:
  group_by(reviewer_identity)
  | map(
      . as $group
      | ($group | map(.waiting_s | humanize | length) | max) as $wmax
      | ($group | map(short_ref | length) | max) as $nmax
      | {
          type: "rich_text",
          elements: ([
            {
              type: "rich_text_section",
              elements: [
                {type: "text", text: .[0].reviewer, style: {bold: true}},
                if .[0].reviewer_type == "Team" then {type: "text", text: " (team)"} else empty end,
                {type: "text", text: "  ·  \(plural(length; "PR"))"}
              ]
            }
          ] + ($group | map(
            (.waiting_s | humanize) as $w
            | "+\(.additions)/-\(.deletions)" as $sz
            | short_ref as $ref
            | {
                type: "rich_text_section",
                elements: ([
                  {type: "emoji", name: (.waiting_s | age_name)},
                  {type: "text",  text: " "},
                  {type: "text",  text: rpad($w; $wmax), style: {bold: true, code: true}},
                  {type: "text",  text: "  "},
                  {type: "link",  url: .url, text: rpad($ref; $nmax)},
                  {type: "text",  text: "  "}
                ] + (.title | title_elements) + [
                  if .category == "external" and .author then
                    {type: "text", text: " by \(.author)"}
                  else empty end,
                  {type: "text", text: " "},
                  {type: "text", text: "(\($sz))", style: {bold: true}}
                ])
              }
          )))
        }
    );

def contribution_blocks($title):
  if length > 0 then [header_block($title)] + reviewer_blocks else [] end;

if length == 0 then
  {
    blocks: [
      header_block("Pending Review Requests"),
      {type: "section", text: {type: "mrkdwn",
        text: ":tada: No pending review requests across the tracked repos."}}
    ]
  }
else
  ([.[] | reviewer_identity] | unique | length) as $reviewer_count
  | ([.[].repo] | unique | length) as $repo_count
  | {
      blocks: (
        [
          header_block("Pending Review Requests"),
          {type: "context", elements: [
            {type: "mrkdwn", text: "\(plural(length; "pending review")) across \(plural($reviewer_count; "reviewer")) and \(plural($repo_count; "repo"))"}
          ]}
        ]
        + (map(select(.category == "internal")) | reviewer_blocks)
        + (map(select(.category == "external")) | contribution_blocks("External Contributions"))
        + (map(select(.category == "dependabot")) | contribution_blocks("Dependabot"))
      )
    }
end
