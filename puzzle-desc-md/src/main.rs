/*
 * Copyright (c) 2019 Erik Nordstrøm <erik@nordstroem.no>
 *
 * Permission to use, copy, modify, and/or distribute this software for any
 * purpose with or without fee is hereby granted, provided that the above
 * copyright notice and this permission notice appear in all copies.
 *
 * THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
 * WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
 * ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
 * WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
 * ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
 * OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
 */

use clap::load_yaml;
use clap::crate_version;
use clap::App;
use regex::Regex;

#[derive(PartialEq, Debug)]
enum TokenType
{
  Em,
  Code,
  PreCode,
}

const MD_EM:   &'static str = "*";
const MD_CODE: &'static str = "`";
const MD_LI:   &'static str = "  - ";
const MD_PRE_CODE_BEGIN: &'static str = "```text";
const MD_PRE_CODE_END:   &'static str = "```";

fn main () -> std::io::Result<()>
{
  let yaml = load_yaml!("cli.yaml");
  let args = App::from_yaml(yaml).version(crate_version!()).get_matches();

  let output_fmt_docstring = args.is_present("output_fmt_docstring");

  let html_frag_str = std::fs::read_to_string(args.value_of("html_article_fragment_file").unwrap())?;
  let html_frag_str = html_frag_str.trim_end();

  let (article_opening_tag, html_frag_str) = html_frag_str.split_at(26);
  assert_eq!(article_opening_tag, "<article class=\"day-desc\">");

  let (html_frag_str, article_closing_tag) = html_frag_str.split_at(html_frag_str.len() - 10);
  assert_eq!(article_closing_tag, "</article>");

  let mut md_lines: Vec<Vec<&str>> = vec![];

  let heading_re = Regex::new("^<h2[^>]*>--- (.*) ---</h2>").unwrap();
  let heading_cap = heading_re.captures_iter(html_frag_str).next().unwrap();
  let heading = format!("### {}", &heading_cap[1]);
  md_lines.push(vec![&heading]);
  let (_, html_frag_str) = html_frag_str.split_at(heading_cap[0].len());

  let mut parsing_stack_open_tags = vec![];

  for line in html_frag_str.lines()
  {
    if line.starts_with("<p>")
    {
      let (_, line) = line.split_at(3);
      let (line, p_closing_tag) = line.split_at( line.len() - 4);
      assert_eq!(p_closing_tag, "</p>");
      md_lines.push(vec![]);
      // TODO: Handle line contents.
      md_lines.push(vec![line]);
    }
    else if line == "<ul>"
      { md_lines.push(vec![]); }
    else if line == "</ul>" {}
    else if line.starts_with("<li>")
    {
      let (_, line) = line.split_at(4);
      let (line, p_closing_tag) = line.split_at( line.len() - 5);
      assert_eq!(p_closing_tag, "</li>");
      // TODO: Handle line contents for li type.
      md_lines.push(vec![MD_LI, line]);
    }
    else if line.starts_with("<pre><code>")
    {
      let (_, line) = line.split_at(11);
      md_lines.push(vec![]);
      md_lines.push(vec![MD_PRE_CODE_BEGIN]);

      if line.ends_with("</code></pre>")
      {
        let (line, _) = line.split_at(line.len() - 13);
        if line.len() > 0
          { md_lines.push(strip_any_em_tags(line)); }
        md_lines.push(vec![MD_PRE_CODE_END]);
      }
      else
      {
        parsing_stack_open_tags.push(TokenType::PreCode);
        if line.len() > 0
          { md_lines.push(strip_any_em_tags(line)); }
      }
    }
    else if line.ends_with("</code></pre>")
    {
      let popped = parsing_stack_open_tags.pop().unwrap();
      assert_eq!(popped, TokenType::PreCode);
      let (line, _) = line.split_at(line.len() - 13);
      if line.len() > 0
        { md_lines.push(strip_any_em_tags(line)); }
      md_lines.push(vec![MD_PRE_CODE_END]);
    }
    // TODO: Else if PreCode on parsing stack
    else
    {
      md_lines.push(vec![line]);
    };
  }

  assert_eq!(parsing_stack_open_tags.len(), 0);

  for line in md_lines
  {
    if output_fmt_docstring { print!("///"); if line.len() > 0 { print!(" "); } }
    for str in line
      { print!("{}", str); }
    println!();
  }

  //println!("{}", html_frag_str);

  Ok(())
}

fn strip_any_em_tags (line: &str) -> Vec<&str>
{
  // TODO
  vec![line]
}
