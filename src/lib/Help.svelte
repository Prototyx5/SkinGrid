<script lang="ts">
  let { label, text }: { label: string; text: string } = $props();
</script>

<span>
  <button aria-label={label} aria-describedby="help-text">?</button>
  <span role="tooltip" id="help-text">{text}</span>
</span>

<style>
  span {
    position: relative;
    display: inline-grid;
    align-items: center;
  }
  button {
    width: 26px;
    height: 26px;
    border: 1px solid rgb(255 255 255 / 0.45);
    border-radius: 50%;
    background: rgb(10 12 16 / 0.55);
    font-size: 13px;
    font-weight: 600;
    line-height: 1;
  }
  button:hover {
    border-color: #fff;
  }
  [role="tooltip"] {
    position: absolute;
    top: calc(100% + 10px);
    right: -8px;
    z-index: 2;
    padding: 9px 14px;
    border-radius: 10px;
    background: var(--text);
    color: var(--bg);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    visibility: hidden;
    opacity: 0;
    transition: opacity 0.15s;
  }
  span:hover > [role="tooltip"],
  button:focus-visible + [role="tooltip"] {
    visibility: visible;
    opacity: 1;
  }
</style>
