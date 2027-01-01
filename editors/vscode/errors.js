// Reads the error that `quartile check` prints.

/**
 * @param {string} output
 * @returns {{message: string, line: number, column: number, length: number} | null}
 *   Line and column count from 0. An error without a place is put on the line it names.
 */
function parseError(output) {
  const text = output.replace(/\r\n/g, "\n");
  const start = /^error: (.*)$/m.exec(text);
  if (!start) return null;
  const help = /^ *= help: (.*)$/m.exec(text);
  const message = start[1] + (help ? `\n${help[1]}` : "");
  const place = /^ *--> .*:(\d+):(\d+)$/m.exec(text);
  if (!place) {
    const line = / on line (\d+)/.exec(start[1]);
    return { message, line: line ? line[1] - 1 : 0, column: 0, length: 0 };
  }
  const marks = /^ *\| *(\^+)$/m.exec(text);
  return { message, line: place[1] - 1, column: place[2] - 1, length: marks ? marks[1].length : 1 };
}

module.exports = { parseError };
