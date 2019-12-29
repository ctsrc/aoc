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
enum TagToken
{
  Em,
  Code,
  A,
  PreCode,
  Span,
}

const MD_EM:             &'static str = "*";
const MD_CODE:           &'static str = "`";
const MD_A_TEXT_BEGIN:   &'static str = "[";
const MD_A_TEXT_END:     &'static str = "]";
const MD_LI:             &'static str = "  - ";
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
      md_lines.push(treat_line_contents_for_p(line));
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
          { md_lines.push(strip_any_em_tags_in_code(line)); }
        md_lines.push(vec![MD_PRE_CODE_END]);
      }
      else
      {
        parsing_stack_open_tags.push(TagToken::PreCode);
        if line.len() > 0
          { md_lines.push(strip_any_em_tags_in_code(line)); }
      }
    }
    else if line.ends_with("</code></pre>")
    {
      let popped = parsing_stack_open_tags.pop().unwrap();
      assert_eq!(popped, TagToken::PreCode);
      let (line, _) = line.split_at(line.len() - 13);
      if line.len() > 0
        { md_lines.push(strip_any_em_tags_in_code(line)); }
      md_lines.push(vec![MD_PRE_CODE_END]);
    }
    else if parsing_stack_open_tags.contains(&TagToken::PreCode)
    {
      md_lines.push(strip_any_em_tags_in_code(line));
    }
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

fn strip_any_em_tags_in_code (line: &str) -> Vec<&str>
{
  let mut ret = vec![];
  let mut line = line;

  while let Some(em_open_pos) = line.find("<em>")
  {
    let (part, line_remain) = line.split_at(em_open_pos);
    if part.len() > 0 { ret.push(part); }
    let (_, line_remain) = line_remain.split_at(4);

    let em_close_pos = line_remain.find("</em>").unwrap();
    let (part, line_remain) = line_remain.split_at(em_close_pos);
    if part.len() > 0 { ret.push(part); }
    let (_, line_remain) = line_remain.split_at(5);

    line = line_remain;
  }

  if line.len() > 0 { ret.push(line); }

  ret
}

fn treat_line_contents_for_p (line: &str) -> Vec<&str>
{
  let mut ret = vec![];
  let mut line = line;

  while let Some(opening_tag_start_pos) = line.find("<")
  {
    let (part, line_remain) = line.split_at(opening_tag_start_pos);
    if part.len() > 0 { ret.push(part); }

    let opening_tag_end_pos = line_remain.find(">").unwrap();
    let (opening_tag, line_remain) = line_remain.split_at(opening_tag_end_pos + 1);
    let tag_name = get_tag_name(opening_tag);

    let closing_tag = ["</", tag_name, ">"].join("");
    let closing_tag_pos = line_remain.find(&closing_tag).unwrap();
    let (in_tag, line_remain) = line_remain.split_at(closing_tag_pos);
    let (_, line_remain) = line_remain.split_at(closing_tag.len());

    let tag_token = match tag_name
    {
      "em"   => TagToken::Em,
      "code" => TagToken::Code,
      "span" => TagToken::Span,
      "a"    => TagToken::A,
      &_     => panic!("Unknown tag name `{}' in tag {}", tag_name, opening_tag),
    };

    push_md_in_p(&mut ret, &tag_token, true);

    match in_tag.find("<")
    {
      Some(_) =>
      {
        if tag_token == TagToken::Code
        {
          ret.copy_from_slice(&strip_any_em_tags_in_code(in_tag))
        }
        else
        {
          println!("At tag {}", opening_tag);
          println!("Inside: {}", in_tag);
          unimplemented!()
        }
      },
      None    => ret.push(in_tag),
    }

    push_md_in_p(&mut ret, &tag_token, false);

    line = line_remain;
  }

  if line.len() > 0 { ret.push(line); }

  ret
}

fn get_tag_name (text: &str) -> &str
{
  &text[1..text.find(" ").unwrap_or(text.find(">").unwrap())]
}

fn push_md_in_p (ret: &mut Vec<&str>, tag_token: &TagToken, opening: bool)
{
  match tag_token
  {
    TagToken::Em      => ret.push(MD_EM),
    TagToken::Code    => ret.push(MD_CODE),
    TagToken::A       => ret.push(if opening { MD_A_TEXT_BEGIN } else { MD_A_TEXT_END }),
    TagToken::Span    => (), // we ignore the <span whatever=blah> opening and closing tags.
    TagToken::PreCode => (), // <pre><code> and </code></pre> is not relevant in this context
  }
}
