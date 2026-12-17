import { describe, expect, it } from 'vitest';
import { fileUriToPath, pathsFromText } from './paths';

describe('fileUriToPath', () => {
  it('decodes Linux file URIs', () => {
    expect(fileUriToPath('file:///home/jzy/Obrazy/zrzut%20ekranu%20%C5%BC.jpg')).toBe(
      '/home/jzy/Obrazy/zrzut ekranu ż.jpg'
    );
  });
  it('accepts localhost as host', () => {
    expect(fileUriToPath('file://localhost/tmp/a.png')).toBe('/tmp/a.png');
  });
  it('strips the slash before a Windows drive letter', () => {
    expect(fileUriToPath('file:///C:/Users/x/a.jpg')).toBe('C:/Users/x/a.jpg');
  });
  it('rejects remote hosts and malformed escapes', () => {
    expect(fileUriToPath('file://server/share/a.jpg')).toBeNull();
    expect(fileUriToPath('file:///tmp/%E0%A4%A.jpg')).toBeNull();
  });
});

describe('pathsFromText', () => {
  it('keeps plain and quoted image paths', () => {
    expect(pathsFromText('/tmp/a.jpg\r\n"C:\\shots\\b.PNG"\n/tmp/notes.txt')).toEqual([
      '/tmp/a.jpg',
      'C:\\shots\\b.PNG'
    ]);
  });
  it('converts a text/uri-list with comments', () => {
    const list = '# copied\r\nfile:///home/u/a%20b.jpeg\r\nfile:///home/u/c.png\r\nfile:///home/u/d.gif\r\n';
    expect(pathsFromText(list)).toEqual(['/home/u/a b.jpeg', '/home/u/c.png']);
  });
  it('ignores empty input', () => {
    expect(pathsFromText('')).toEqual([]);
  });
});
