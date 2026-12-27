# Build context contains only the static Linux executable and license.
FROM scratch
COPY --chown=0:0 momentum-sync /momentum-sync
COPY --chown=0:0 LICENSE /LICENSE
ENV MOMENTUM_ROOT=/data
USER 65532:65532
EXPOSE 52345/tcp
STOPSIGNAL SIGINT
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 CMD ["/momentum-sync","momentum","status"]
ENTRYPOINT ["/momentum-sync","--file-keys","momentum"]
CMD ["serve"]
